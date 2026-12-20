//! MP4'ten ses çıkarma: M4A, MP3, WAV ve FLAC (sistemdeki FFmpeg ile).
//!
//! Kalite kuralları (TASK-005):
//! - M4A: kaynak ses AAC veya ALAC ise akış yeniden kodlanmadan kopyalanır;
//!   kayıp yoktur ve çıktı her zaman videodan küçüktür. Başka bir codec'te
//!   (nadir) 256 kbps AAC'ye kodlanır.
//! - MP3: kaynak ses zaten MP3 ise akış kopyalanır (kayıpsız); değilse LAME
//!   VBR V0 ile kodlanır. MP3 kayıplı bir biçimdir; V0 duyulabilir fark
//!   bırakmayan en yüksek VBR ayarıdır.
//! - WAV / FLAC: kayıpsızdır. Örnekleme hızı ve kanal sayısı korunur; bit
//!   derinliği kayıplı kaynakta 16-bit (AAC vb. 16-bit üzerinde anlamlı bilgi
//!   taşımaz), kayıpsız yüksek çözünürlüklü kaynakta 24-bit seçilir.
//!
//! WAV sıkıştırılmadığı için kısa veya düşük bit hızlı videolarda orijinal
//! MP4'ten büyük olabilir; dosya yine yazılır, arayüz büyümeyi gösterir.

use std::fs;
use std::path::Path;

use crate::common::{file_size, unique_sibling, Outcome, Progress, Stage};
use crate::video;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    M4a,
    Mp3,
    Wav,
    Flac,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::M4a => "m4a",
            Format::Mp3 => "mp3",
            Format::Wav => "wav",
            Format::Flac => "flac",
        }
    }

    /// FFmpeg'in `-f` ile beklediği kapsayıcı adı (M4A için `ipod`).
    fn muxer(self) -> &'static str {
        match self {
            Format::M4a => "ipod",
            other => other.extension(),
        }
    }
}

/// Kayıplı ses codec'leri; bunlardan çözülen ses 16-bit ile tam temsil edilir.
const LOSSY_CODECS: [&str; 8] = ["aac", "mp3", "mp2", "opus", "vorbis", "ac3", "eac3", "dts"];

/// `ffmpeg -i` çıktısındaki ilk ses akışının özeti.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SourceAudio {
    pub codec: String,
    /// Kayıpsız ve 16-bit üzeri (ör. 24-bit ALAC / PCM) kaynak.
    pub high_bit_depth: bool,
}

pub(crate) fn parse_source_audio(text: &str) -> Option<SourceAudio> {
    let line = text.lines().find(|l| l.contains("Audio: "))?;
    let details = line.split("Audio: ").nth(1)?;
    let codec = details.split([' ', ',']).next()?.to_ascii_lowercase();
    let lossy = LOSSY_CODECS.contains(&codec.as_str());
    let wide = ["24 bit", "32 bit", "s24", "s32", "flt", "dbl"]
        .iter()
        .any(|marker| details.contains(marker));
    Some(SourceAudio { high_bit_depth: !lossy && wide, codec })
}

/// Kodlayıcı argümanları (çıktı biçimine ve kaynağa göre).
fn codec_args(format: Format, source: &SourceAudio) -> Vec<&'static str> {
    match format {
        Format::M4a if matches!(source.codec.as_str(), "aac" | "alac") => {
            vec!["-c:a", "copy", "-movflags", "+faststart"]
        }
        Format::M4a => vec!["-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart"],
        Format::Mp3 if source.codec == "mp3" => vec!["-c:a", "copy"],
        Format::Mp3 => vec!["-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"],
        Format::Wav if source.high_bit_depth => vec!["-c:a", "pcm_s24le", "-rf64", "auto"],
        Format::Wav => vec!["-c:a", "pcm_s16le", "-rf64", "auto"],
        Format::Flac if source.high_bit_depth => {
            vec!["-c:a", "flac", "-compression_level", "8", "-sample_fmt", "s32", "-bits_per_raw_sample", "24"]
        }
        Format::Flac => vec!["-c:a", "flac", "-compression_level", "8", "-sample_fmt", "s16"],
    }
}

/// `input` videosunun ilk ses akışını `<ad>.<m4a|mp3|wav|flac>` olarak yazar.
pub fn extract(input: &Path, format: Format, report: &mut dyn FnMut(Progress)) -> Result<Outcome, String> {
    let (ffmpeg, _) =
        video::find_ffmpeg().ok_or("FFmpeg bulunamadı. MP4'ten ses çıkarmak için FFmpeg kurulmalı.")?;
    let original_size = file_size(input)?;
    report(Progress::new(0, Stage::Reading));

    let text = video::probe_text(&ffmpeg, input)?;
    let source = parse_source_audio(&text).ok_or("Bu videoda ses akışı bulunamadı.")?;
    let duration = video::parse_duration(&text);

    let stem = input.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default();
    let output = unique_sibling(input, &stem, format.extension());
    let partial = output.with_extension(format!("{}.part", format.extension()));

    let mut args: Vec<String> = ["-hide_banner", "-nostdin", "-y", "-i"].map(String::from).to_vec();
    args.push(input.to_string_lossy().into_owned());
    args.extend(["-map", "0:a:0", "-vn", "-sn", "-dn", "-map_metadata", "0"].map(String::from));
    args.extend(codec_args(format, &source).into_iter().map(String::from));
    args.extend(["-progress", "pipe:1", "-nostats", "-f", format.muxer()].map(String::from));
    args.push(partial.to_string_lossy().into_owned());

    if let Err(e) = video::run_ffmpeg(&ffmpeg, &args, duration, Stage::Audio, report) {
        let _ = fs::remove_file(&partial);
        return Err(e);
    }

    report(Progress::new(99, Stage::Saving));
    let size = file_size(&partial)?;
    fs::rename(&partial, &output).map_err(|e| format!("Çıktı yazılamadı: {e}"))?;
    report(Progress::new(100, Stage::Saving));
    Ok(Outcome {
        output_path: Some(output.to_string_lossy().into_owned()),
        original_size,
        compressed_size: size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;

    const AAC_SOURCE: &str = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'a.mp4':
  Duration: 00:00:02.00, start: 0.000000, bitrate: 900 kb/s
  Stream #0:0[0x1](und): Video: h264 (High), yuv420p, 320x240, 30 fps
  Stream #0:1[0x2](und): Audio: aac (LC) (mp4a / 0x6134706D), 48000 Hz, stereo, fltp, 128 kb/s";

    #[test]
    fn parses_lossy_source_as_16_bit() {
        let source = parse_source_audio(AAC_SOURCE).unwrap();
        assert_eq!(source, SourceAudio { codec: "aac".into(), high_bit_depth: false });
        assert_eq!(codec_args(Format::Wav, &source)[1], "pcm_s16le");
        assert_eq!(codec_args(Format::Mp3, &source)[..4], ["-c:a", "libmp3lame", "-q:a", "0"]);
        assert_eq!(codec_args(Format::M4a, &source)[..2], ["-c:a", "copy"]);
    }

    #[test]
    fn detects_hi_res_lossless_and_mp3_copy() {
        let alac = parse_source_audio("  Stream #0:1: Audio: alac (alac / 0x63616C61), 96000 Hz, stereo, s32p (24 bit)")
            .unwrap();
        assert!(alac.high_bit_depth);
        assert_eq!(codec_args(Format::Wav, &alac)[1], "pcm_s24le");
        assert!(codec_args(Format::Flac, &alac).contains(&"24"));

        let mp3 = parse_source_audio("  Stream #0:1: Audio: mp3 (mp3float) (mp4a / 0x6134706D), 44100 Hz, stereo, fltp, 320 kb/s")
            .unwrap();
        assert_eq!(codec_args(Format::Mp3, &mp3), ["-c:a", "copy"]);
        // MP3 sesi M4A'ya kopyalanmaz; AAC'ye kodlanır.
        assert_eq!(codec_args(Format::M4a, &mp3)[..2], ["-c:a", "aac"]);
        assert_eq!(codec_args(Format::M4a, &alac)[..2], ["-c:a", "copy"]);
        assert!(parse_source_audio("  Stream #0:0: Video: h264, 640x480").is_none());
    }

    /// Sistemde FFmpeg yoksa entegrasyon testleri atlanır.
    fn ffmpeg() -> Option<PathBuf> {
        let found = video::find_ffmpeg().map(|(p, _)| p);
        if found.is_none() {
            eprintln!("FFmpeg bulunamadı; ses entegrasyon testi atlandı.");
        }
        found
    }

    fn make_video(ffmpeg: &Path, dir: &Path, name: &str, audio: Option<&str>) -> PathBuf {
        let out = dir.join(name);
        let mut cmd = Command::new(ffmpeg);
        cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc2=size=320x240:rate=25"]);
        if let Some(codec) = audio {
            cmd.args(["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000", "-ac", "2", "-c:a", codec]);
        }
        let status = cmd
            .args(["-t", "2", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p"])
            .arg(&out)
            .status()
            .unwrap();
        assert!(status.success());
        out
    }

    /// İlk ses akışının 16-bit PCM'e çözülmüş örneklerinin MD5'i; iki dosyanın
    /// sesinin örnek örnek aynı olup olmadığını gösterir.
    fn pcm_md5(ffmpeg: &Path, path: &Path) -> String {
        let out = Command::new(ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(path)
            .args(["-map", "0:a:0", "-c:a", "pcm_s16le", "-f", "md5", "-"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("compression-audio-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn extracts_mp3_wav_flac_keeping_rate_and_channels() {
        let Some(ff) = ffmpeg() else { return };
        let dir = temp_dir("formats");
        let video_path = make_video(&ff, &dir, "klip.mp4", Some("aac"));

        let mut sizes = Vec::new();
        for (format, codec) in [(Format::Mp3, "mp3"), (Format::Wav, "pcm_s16le"), (Format::Flac, "flac")] {
            let mut percents = Vec::new();
            let out = extract(&video_path, format, &mut |p| percents.push(p.percent)).unwrap();
            let path = PathBuf::from(out.output_path.unwrap());
            assert_eq!(path, dir.join(format!("klip.{}", format.extension())));
            let info = video::probe_text(&ff, &path).unwrap();
            assert!(info.contains(&format!("Audio: {codec}")), "{info}");
            assert!(info.contains("48000 Hz") && info.contains("stereo"), "{info}");
            let duration = video::parse_duration(&info).unwrap();
            assert!((duration - 2.0).abs() < 0.1, "{duration}");
            assert_eq!(*percents.last().unwrap(), 100);
            if format != Format::Mp3 {
                // Kayıpsız: çözülen örnekler kaynakla birebir aynı.
                assert_eq!(pcm_md5(&ff, &path), pcm_md5(&ff, &video_path), "{format:?}");
            }
            sizes.push(out.compressed_size);
        }
        // 2 sn × 48 kHz × 2 kanal × 2 bayt ≈ 384 KB WAV; FLAC daha küçük, MP3 en küçük.
        let [mp3, wav, flac] = sizes[..] else { unreachable!() };
        assert!((380_000..400_000).contains(&wav), "{wav}");
        assert!(flac < wav && mp3 < flac, "{mp3} {flac} {wav}");

        // Var olan çıktının üzerine yazılmaz.
        let again = extract(&video_path, Format::Mp3, &mut |_| {}).unwrap();
        assert_eq!(PathBuf::from(again.output_path.unwrap()), dir.join("klip (2).mp3"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn m4a_copies_aac_losslessly_and_is_smaller() {
        let Some(ff) = ffmpeg() else { return };
        let dir = temp_dir("m4a");
        let video_path = make_video(&ff, &dir, "klip.mp4", Some("aac"));
        let out = extract(&video_path, Format::M4a, &mut |_| {}).unwrap();
        let path = PathBuf::from(out.output_path.unwrap());
        assert_eq!(path, dir.join("klip.m4a"));
        let info = video::probe_text(&ff, &path).unwrap();
        assert!(info.contains("Audio: aac") && !info.contains("Video:"), "{info}");
        assert_eq!(pcm_md5(&ff, &path), pcm_md5(&ff, &video_path));
        assert!(out.compressed_size < out.original_size);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn copies_mp3_audio_and_rejects_silent_video() {
        let Some(ff) = ffmpeg() else { return };
        let dir = temp_dir("copy");
        let with_mp3 = make_video(&ff, &dir, "mp3li.mp4", Some("libmp3lame"));
        let out = extract(&with_mp3, Format::Mp3, &mut |_| {}).unwrap();
        // Kopyalandıysa çözülen ses birebir aynıdır; yeniden kodlansaydı değişirdi.
        assert_eq!(pcm_md5(&ff, Path::new(out.output_path.as_ref().unwrap())), pcm_md5(&ff, &with_mp3));

        let silent = make_video(&ff, &dir, "sessiz.mp4", None);
        let err = extract(&silent, Format::Wav, &mut |_| {}).unwrap_err();
        assert!(err.contains("ses akışı"), "{err}");
        assert!(!dir.join("sessiz.wav").exists() && !dir.join("sessiz.wav.part").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
