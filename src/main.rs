use std::env::args;
use make_diary::make_diary;
use day_arg::DayArg;

use crate::make_index::update_index;

mod make_diary;
mod day_arg;
mod make_index;

fn main() {
    let args: Vec<String> = args().collect();
   //  println!("{:?}", args);
    if matches!(args.get(1).map(String::as_str), Some("index")) {
        if let Err(e) = update_index() {
            eprintln!("index 更新に失敗しました: {}", e);
        }
        return;
    }

   let day_arg = args
        .get(1)
        .map(|s| s.parse::<DayArg>())
        .unwrap_or(Ok(DayArg::Today));
    
   let day_arg = match day_arg {
      Ok(v) => v,
      Err(e) => {
            eprintln!("{}", e);
            return;
      }
   };
    make_diary(day_arg.offset());
}
