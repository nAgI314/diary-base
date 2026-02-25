use chrono::{Duration, Local};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, fs::File};

use crate::make_index::make_index;

pub fn make_diary(days_ago: i64) {
    let date = Local::now().date_naive() - Duration::days(days_ago);
    let local_now = date.to_string();
    // let local_now = Local::now().date_naive().to_string();

    // print!("{}",local_now);
    let date_vec: Vec<&str> = local_now.split("-").collect::<Vec<&str>>();
    // println!("{:?}",date_vec)
    let year = date_vec[0];
    let month = date_vec[1];
    let day = date_vec[2];

    let path_string = format!("primary/{year}/{month}/{day}");
    let path_str = path_string.as_str();
    let path = Path::new(path_str);
    let _ = fs::create_dir_all(path);

    let file_name = Path::new("main.md");

    let file_path = path.join(file_name);
    if file_path.exists() {
        println!("すでにその日のファイルは存在します");
        open_in_vscode(&file_path);
        return;
    }
    let file = File::create(&file_path);
    let display_path = path_string
        .split('/')
        .skip(1) // 先頭（primary）を捨てる
        .collect::<Vec<_>>()
        .join("/");
    let _ = file
        .unwrap()
        .write_all(format!("# {display_path}").as_bytes());

    if let Err(e) = make_index(&local_now) {
        eprintln!("index.json の更新に失敗しました: {e}");
    }

    open_in_vscode(&file_path);
    
}

fn open_in_vscode(file_path: &PathBuf) {
    if let Err(e) = Command::new("code.cmd")
        .arg(&file_path)
        .status()
    {
        eprintln!("VS Code でファイルを開けませんでした: {}", e);
    }
}
