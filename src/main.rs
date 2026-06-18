#![allow(dead_code, unused_imports)]
slint::include_modules!();
mod save;


use save::save_text_to_file;

fn main() {
    let main_window = MainWindow::new().unwrap();

    // 处理加密按钮点击
    main_window.on_encrypt_clicked(|text, key| {
        println!("加密: 文本={}, 密钥={}", text, key);
    });

    // 处理解密按钮点击
    main_window.on_decrypt_clicked(|text, key| {
        println!("解密: 文本={}, 密钥={}", text, key);
    });

    // 处理保存按钮点击
    main_window.on_save_clicked({
        let main_window = main_window.as_weak();
        move || {
            let window = main_window.upgrade().unwrap();
            let output = window.get_output_text().to_string();
            if output.is_empty() {
                println!("输出为空，无需保存");
                return;
            }
            match save_text_to_file(&output, "output.txt") {
                Ok(_) => println!("已保存到 output.txt"),
                Err(e) => println!("{}", e),
            }
        }
    });

    // 处理导入按钮点击
    main_window.on_import_clicked(|| {
        println!("导入Excel");
    });

    main_window.run().unwrap();

    
     
 }










