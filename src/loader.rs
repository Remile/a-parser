// src/loader.rs
use std::io::Read;
use std::path::PathBuf;

/// 处理块边界的行缓冲区
pub struct LineBuffer {
    buffer: String,
}

impl LineBuffer {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.buffer
    }

    /// 处理新块，返回完整的行
    pub fn process_chunk(&mut self, chunk: &str) -> Vec<String> {
        // 合并上次的残留
        if !self.buffer.is_empty() {
            let mut combined = String::new();
            std::mem::swap(&mut combined, &mut self.buffer);
            combined.push_str(chunk);
            self.split_lines(&combined)
        } else {
            self.split_lines(chunk)
        }
    }

    fn split_lines(&mut self, data: &str) -> Vec<String> {
        let mut lines: Vec<&str> = data.lines().collect();

        // 如果原数据末尾没有\n，最后一行是不完整的
        if !data.ends_with('\n') {
            if let Some(incomplete) = lines.pop() {
                self.buffer.push_str(incomplete);
            }
        }

        lines.into_iter().map(String::from).collect()
    }
}

impl Default for LineBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// 流式文件加载器
pub struct FileLoader {
    path: PathBuf,
    file: Option<std::io::BufReader<std::fs::File>>,
    chunk_size: usize,
    position: u64,
}

impl FileLoader {
    pub fn new(path: PathBuf, chunk_size: usize) -> anyhow::Result<Self> {
        Ok(Self {
            path,
            file: None,
            chunk_size,
            position: 0,
        })
    }

    pub fn open(&mut self) -> anyhow::Result<()> {
        let file = std::fs::File::open(&self.path)?;
        self.file = Some(std::io::BufReader::with_capacity(
            self.chunk_size * 1024,
            file,
        ));
        Ok(())
    }

    pub fn read_chunk(&mut self) -> anyhow::Result<Option<String>> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("File not opened"))?;

        let mut buffer = vec![0u8; self.chunk_size * 1024];
        let bytes_read = match file.read(&mut buffer) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) => return Err(anyhow::anyhow!("Read error: {}", e)),
        };

        buffer.truncate(bytes_read);
        self.position += bytes_read as u64;

        Ok(Some(String::from_utf8_lossy(&buffer).to_string()))
    }

    pub fn position(&self) -> u64 {
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_line_buffer_complete_lines() {
        let mut buffer = LineBuffer::new();
        let lines = buffer.process_chunk("line1\nline2\nline3\n");
        assert_eq!(lines, vec!["line1", "line2", "line3"]);
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_line_buffer_incomplete_line() {
        let mut buffer = LineBuffer::new();
        let lines = buffer.process_chunk("line1\nline2");
        assert_eq!(lines, vec!["line1"]);
        assert_eq!(buffer.as_str(), "line2");
    }

    #[test]
    fn test_line_buffer_continuation() {
        let mut buffer = LineBuffer::new();
        buffer.process_chunk("line1");
        let lines = buffer.process_chunk("line2\nline3\n");
        assert_eq!(lines, vec!["line1line2", "line3"]);
    }

    #[test]
    fn test_file_loader_basic() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "line1").unwrap();
        writeln!(file, "line2").unwrap();

        let mut loader = FileLoader::new(file.path().to_path_buf(), 64).unwrap();
        loader.open().unwrap();
        let chunk = loader.read_chunk().unwrap().unwrap();
        assert!(chunk.contains("line1"));
    }
}
