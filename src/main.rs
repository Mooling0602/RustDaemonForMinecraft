use rustyline::{error::ReadlineError, DefaultEditor};
use std::time::{Duration, Instant};

fn main() {
    println!("RustDaemon for Minecraft - 交互式终端启动中...");
    println!("输入 :exit 退出，或按下 Ctrl+C 两次退出。");

    // 创建 rustyline 编辑器
    let mut rl = DefaultEditor::new().expect("无法初始化 rustyline 编辑器");

    // 启用历史功能（rustyline v17 默认不会保存）
    // 这里使用内存历史，也可指定文件路径保存持久化历史
    rl.load_history(".rustdaemon_history").ok();

    let mut last_ctrl_c: Option<Instant> = None;

    loop {
        match rl.readline("> ") {
            Ok(line) => {
                let line = line.trim();

                if line.is_empty() {
                    continue;
                }

                // 保存历史命令
                rl.add_history_entry(line).ok();

                if line == ":exit" {
                    println!("正在退出 RustDaemon for Minecraft...");
                    break;
                }

                println!("执行命令: {}", line);
            }

            Err(ReadlineError::Interrupted) => {
                let now = Instant::now();
                if let Some(last) = last_ctrl_c {
                    if now.duration_since(last) < Duration::from_secs(5) {
                        println!("\n检测到第二次 Ctrl+C，正在退出...");
                        break;
                    } else {
                        println!("\nCtrl+C 超时，重置退出计时器。");
                        last_ctrl_c = Some(now);
                    }
                } else {
                    // 第一次 Ctrl+C：不清屏，只给出提示
                    println!("\n(提示) 按下 Ctrl+C：再次按下即可退出（5 秒内有效）");
                    last_ctrl_c = Some(now);
                }
            }

            Err(ReadlineError::Eof) => {
                println!("\n检测到 EOF，正在退出...");
                break;
            }

            Err(err) => {
                println!("发生错误: {:?}", err);
                break;
            }
        }
    }

    // 尝试保存历史到文件
    if let Err(e) = rl.save_history(".rustdaemon_history") {
        eprintln!("无法保存命令历史: {:?}", e);
    }

    println!("RustDaemon for Minecraft 已退出。");
}
