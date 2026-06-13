use anyhow::Result;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct VectorStore {
    pub path: PathBuf,
}

impl VectorStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn clear(&self) -> Result<()> {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.path)?;
        Ok(())
    }

    pub fn append_vector(&self, vector: &[f32], text: &str) -> Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;

        let vector_len = vector.len() as u32;
        file.write_all(&vector_len.to_le_bytes())?;

        let bytes = unsafe {
            std::slice::from_raw_parts(
                vector.as_ptr() as *const u8,
                vector.len() * std::mem::size_of::<f32>(),
            )
        };
        file.write_all(bytes)?;

        let text_len = text.len() as u32;
        file.write_all(&text_len.to_le_bytes())?;

        file.write_all(text.as_bytes())?;

        file.flush()?;

        Ok(())
    }
}
