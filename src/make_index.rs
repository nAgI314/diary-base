use std::{fs, path::Path};
use serde::{Serialize, Deserialize};
use anyhow::Result;

#[derive(Serialize, Deserialize)]
struct DiaryIndex {
    version: u8,
    dates: Vec<String>,
}

pub fn make_index(date_str:&str) -> Result<()>{
    let index_path = Path::new("primary/index.json");
    let mut index = load_index(index_path);
    add_date(&mut index, &date_str);
    save_index(index_path, &index);
    Ok(())
}

fn load_index(path: &Path) -> DiaryIndex {
    if path.exists() {
        let text = fs::read_to_string(path).unwrap();
        // println!("{:?}",text);
        serde_json::from_str(&text).unwrap()
    } else {
        DiaryIndex {
            version: 1,
            dates: vec![],
        }
    }
}

fn add_date(index: &mut DiaryIndex, date: &str) {
    if !index.dates.contains(&date.to_string()) {
        index.dates.push(date.to_string());
        index.dates.sort();
    }
}

fn save_index(path: &Path, index: &DiaryIndex) {
    let json = serde_json::to_string_pretty(index).unwrap();
    fs::write(path, json).unwrap();
}

pub fn update_index() -> Result<()> {
    let root = Path::new("primary");
    let index_path = root.join("index.json");

    let mut dates = collect_dates(root)?;
    dates.sort();
    dates.dedup();

    let index = DiaryIndex {
        version: 1,
        dates,
    };

    save_index(&index_path, &index);
    Ok(())
}

fn collect_dates(root: &Path) -> Result<Vec<String>> {
    let mut result = Vec::new();

    for year in fs::read_dir(root)? {
        let year = year?;
        if !year.path().is_dir() {
            continue;
        }

        for month in fs::read_dir(year.path())? {
            let month = month?;
            if !month.path().is_dir() {
                continue;
            }

            for day in fs::read_dir(month.path())? {
                let day = day?;
                if !day.path().is_dir() {
                    continue;
                }

                let main_md = day.path().join("main.md");
                if main_md.exists() {
                    let year_name_os=  year.file_name();
                    let year_str = match year_name_os.to_str() {
                        Some(v) => v,
                        None => continue,
                    };
                    let month_name_os = month.file_name();
                    let month_str = match month_name_os.to_str() {
                        Some(v) => v,
                        None => continue,
                    };
                    let day_name_os = day.file_name();
                    let day_str = match day_name_os.to_str() {
                        Some(v) => v,
                        None => continue,
                    };
                    result.push(format!(
                        "{}-{}-{}",
                        year_str, month_str, day_str
                    ));
                }
            }
        }
    }

    Ok(result)
}
