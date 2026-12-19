//! Fondasi konfigurasi untuk backend text-to-image lokal.
//! Modul ini sengaja tidak berpura-pura menjalankan inferensi: model dan runtime
//! harus tersedia serta lolos pemeriksaan sebelum UI mengaktifkan tombol Generate.
use std::path::{Path, PathBuf};

pub const DEFAULT_WIDTH: u32 = 256;
pub const DEFAULT_HEIGHT: u32 = 256;
pub const MAX_WIDTH: u32 = 384;
pub const MAX_HEIGHT: u32 = 384;
pub const DEFAULT_STEPS: u8 = 4;
pub const MAX_STEPS: u8 = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct GenerationConfig {
    pub prompt: String,
    pub negative_prompt: String,
    pub seed: u64,
    pub width: u32,
    pub height: u32,
    pub steps: u8,
    pub guidance_scale: f32,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            negative_prompt: String::new(),
            seed: 4242,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            steps: DEFAULT_STEPS,
            guidance_scale: 1.5,
        }
    }
}

impl GenerationConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.prompt.trim().is_empty() { return Err("Prompt masih kosong"); }
        if self.width < 128 || self.height < 128 || self.width > MAX_WIDTH || self.height > MAX_HEIGHT {
            return Err("Resolusi awal harus 128–384 piksel pada perangkat RAM rendah");
        }
        if self.width % 8 != 0 || self.height % 8 != 0 { return Err("Resolusi harus kelipatan 8"); }
        if !(1..=MAX_STEPS).contains(&self.steps) { return Err("Steps harus 1–8 pada profil hemat memori"); }
        if !self.guidance_scale.is_finite() || !(0.0..=8.0).contains(&self.guidance_scale) {
            return Err("Guidance scale tidak valid");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryTier { Constrained, Low, Moderate }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryPlan {
    pub tier: MemoryTier,
    pub width: u32,
    pub height: u32,
    pub steps: u8,
    pub max_parallel_jobs: u8,
}

impl MemoryPlan {
    /// available_mb adalah memori yang benar-benar tersedia untuk aplikasi,
    /// bukan total RAM fisik perangkat.
    pub fn from_available_mb(available_mb: u64) -> Self {
        if available_mb < 900 {
            Self { tier: MemoryTier::Constrained, width: 128, height: 128, steps: 2, max_parallel_jobs: 1 }
        } else if available_mb < 1500 {
            Self { tier: MemoryTier::Low, width: 256, height: 256, steps: 4, max_parallel_jobs: 1 }
        } else {
            Self { tier: MemoryTier::Moderate, width: 320, height: 320, steps: 6, max_parallel_jobs: 1 }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPackStatus {
    pub root: PathBuf,
    pub missing_files: Vec<&'static str>,
}

impl ModelPackStatus {
    /// Pemeriksaan struktur paket SD-ONNX; bukan validasi kompatibilitas operator.
    pub fn inspect(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        let required = [
            "text_encoder/model.onnx",
            "unet/model.onnx",
            "vae_decoder/model.onnx",
            "tokenizer/vocab.json",
            "tokenizer/merges.txt",
            "scheduler/scheduler_config.json",
        ];
        let missing_files = required.into_iter().filter(|p| !root.join(p).is_file()).collect();
        Self { root, missing_files }
    }

    pub fn is_complete(&self) -> bool { self.missing_files.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn rejects_oversized_mobile_generation() {
        let mut c = GenerationConfig::default();
        c.prompt = "anime portrait".into();
        c.width = 512;
        assert!(c.validate().is_err());
    }

    #[test]
    fn memory_plan_never_queues_parallel_generation() {
        for available in [256, 900, 1499, 1500, 4096] {
            assert_eq!(MemoryPlan::from_available_mb(available).max_parallel_jobs, 1);
        }
    }

    #[test]
    fn model_pack_reports_missing_components() {
        let root = std::env::temp_dir().join(format!("anime-model-check-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let status = ModelPackStatus::inspect(&root);
        assert!(!status.is_complete());
        assert_eq!(status.missing_files.len(), 6);
        let _ = std::fs::remove_dir_all(root);
    }
}
