use std::fs;
use std::path::Path;

pub fn save_text_to_file(content: &str, path: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|e| format!("保存失败: {}", e))
}

pub fn get_save_path() -> Option<String> {
    // 简单实现：使用固定路径
    // 后续可集成文件对话框
    Some("output.txt".to_string())
}
