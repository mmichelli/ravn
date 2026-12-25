//! The speech models: which ones a recording needs, where they come from, and which are here.
//! Every file is named with its checksum, so that what runs is what Ravn was tried with.

use std::path::{Path, PathBuf};

pub struct File { pub path: &'static str, pub from: &'static str, pub size: u64, pub sha256: &'static str }

/// The Parakeet encoder as sherpa-onnx's release has it, which Elg uses: exported on another day, it differs
/// from the one below in the last digit of its tables of sines.  Either will do.
const SAME: (&str, &str) = ("75746d7d8c3c386eb12e4a853f97bc821c577f2635aba078777ed3466c5dfd2f", "269c3819b33395c9a85b68afa6378d76cb52ccb2f38cb9e657285c23e0a1ebe8");

impl File {
    /// Whether a file with this checksum is this file.
    pub fn is(&self, sha256: &str) -> bool { sha256 == self.sha256 || (self.sha256, sha256) == SAME }
}

const fn file(path: &'static str, from: &'static str, size: u64, sha256: &'static str) -> File { File { path, from, size, sha256 } }

/// Finding speech and telling voices apart: always needed.
const ALWAYS: &[File] = &[
    file("silero_vad.onnx", "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx", 643854, "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6"),
    file("speaker.onnx", "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/wespeaker_en_voxceleb_CAM++.onnx", 29281675, "00eddc01af58afef93d870df1138e41711619b4b7c1c505b48106ee003daa833"),
    file("sherpa-onnx-pyannote-segmentation-3-0/model.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/resolve/9403a6902bb58e3d5ae8c7e77c3422de279db2e0/model.onnx", 5992913, "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079"),
];
/// Norwegian: the National Library's NB-Whisper, exported so that it says when each word was said.
const NORWEGIAN: &[File] = &[
    file("nb-whisper-small-words/nb-whisper-small-encoder.int8.onnx", "https://github.com/mmichelli/ravn/releases/download/models-1/nb-whisper-small-encoder.int8.onnx", 112445397, "654ebb0057d9c46ffd748f6c50022ae9890ae5e2fd737635b1339e9f97e8596b"),
    file("nb-whisper-small-words/nb-whisper-small-decoder.int8.onnx", "https://github.com/mmichelli/ravn/releases/download/models-1/nb-whisper-small-decoder.int8.onnx", 262434151, "277822c326109aa37748c3ca8b4c43f3a52fbe4c23edf9191ace2ec03396d11e"),
    file("nb-whisper-small-words/nb-whisper-small-tokens.txt", "https://github.com/mmichelli/ravn/releases/download/models-1/nb-whisper-small-tokens.txt", 816730, "b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126"),
];
/// 25 European languages: NVIDIA's Parakeet.
const EUROPEAN: &[File] = &[
    file("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/encoder.int8.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/1b9656b62082e659d631466eedad15e7fa75b2e0/encoder.int8.onnx", 653312901, "75746d7d8c3c386eb12e4a853f97bc821c577f2635aba078777ed3466c5dfd2f"),
    file("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/decoder.int8.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/1b9656b62082e659d631466eedad15e7fa75b2e0/decoder.int8.onnx", 11845274, "0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5"),
    file("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/joiner.int8.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/1b9656b62082e659d631466eedad15e7fa75b2e0/joiner.int8.onnx", 6355277, "cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98"),
    file("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/tokens.txt", "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/1b9656b62082e659d631466eedad15e7fa75b2e0/tokens.txt", 93939, "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d"),
];
/// Hearing which language it is, when both of the models above may be needed.
const WHICH: &[File] = &[
    file("sherpa-onnx-whisper-tiny/tiny-encoder.int8.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-whisper-tiny/resolve/65176e2deb88badc814a94058666cadccc29b61c/tiny-encoder.int8.onnx", 12937772, "d24fb083ae3b1041fc24e97971d60e280c9342201fbb67b0ab428a8b4a51a434"),
    file("sherpa-onnx-whisper-tiny/tiny-decoder.int8.onnx", "https://huggingface.co/csukuangfj/sherpa-onnx-whisper-tiny/resolve/65176e2deb88badc814a94058666cadccc29b61c/tiny-decoder.int8.onnx", 89855401, "d2fece8dd42771f1df975c6c0445770d0c292bf7547c2cae04a6c0cc57540925"),
    file("sherpa-onnx-whisper-tiny/tiny-tokens.txt", "https://huggingface.co/csukuangfj/sherpa-onnx-whisper-tiny/resolve/65176e2deb88badc814a94058666cadccc29b61c/tiny-tokens.txt", 816730, "b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126"),
];

/// The files a recording in these languages needs ("no", "en", …; none: any but Norwegian).
pub fn needed(languages: &[String]) -> Vec<&'static File> {
    let norwegian = languages.iter().any(|l| l == "no");
    let others = languages.is_empty() || languages.iter().any(|l| l != "no");
    let groups = [(true, ALWAYS), (norwegian, NORWEGIAN), (others, EUROPEAN), (norwegian && others, WHICH)];
    groups.into_iter().filter(|g| g.0).flat_map(|g| g.1).collect()
}

/// Those of them that are not in a folder.  A file is there when it has its size: it gets its
/// name only once its checksum is right.
pub fn missing(dir: &Path, languages: &[String]) -> Vec<&'static File> {
    needed(languages).into_iter().filter(|f| std::fs::metadata(dir.join(f.path)).map_or(true, |m| m.len() != f.size)).collect()
}

/// Where Elg, Ravn's sister, keeps the same models: what is on the computer is not downloaded again.
pub fn beside(dir: &Path) -> Option<PathBuf> {
    let data = dir.parent()?.parent()?;
    ["elg", "Elg"].iter().map(|n| data.join(n).join("models")).find(|d| d.is_dir() && d != dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_needs_the_models_for_its_languages_and_no_more() {
        let has = |l: &[&str], part: &str| needed(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>()).iter().any(|f| f.path.contains(part));
        assert!(has(&["no"], "nb-whisper") && !has(&["no"], "parakeet") && !has(&["no"], "tiny"));
        assert!(!has(&["en"], "nb-whisper") && has(&["en"], "parakeet") && !has(&["en"], "tiny"));
        assert!(has(&["no", "en"], "nb-whisper") && has(&["no", "en"], "parakeet") && has(&["no", "en"], "tiny"));
        assert!(has(&[], "parakeet") && !has(&[], "nb-whisper"));
        for f in [ALWAYS, NORWEGIAN, EUROPEAN, WHICH].iter().flat_map(|g| g.iter()) { assert!(f.sha256.len() == 64 && f.from.starts_with("https://") && f.size > 0, "{}", f.path) }
    }

    #[test]
    fn half_a_file_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let en = ["en".to_string()];
        assert_eq!(missing(dir.path(), &en).len(), needed(&en).len());
        std::fs::write(dir.path().join("silero_vad.onnx"), "half").unwrap();
        assert_eq!(missing(dir.path(), &en).len(), needed(&en).len());
    }
}
