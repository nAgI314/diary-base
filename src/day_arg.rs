use std::str::FromStr;

#[derive(Debug)]
pub enum DayArg {
    Today,
    Yesterday,
    DaysAgo(i64),
}

impl FromStr for DayArg {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "" | "today" | "t" => Ok(DayArg::Today),
            "yesterday" | "y" => Ok(DayArg::Yesterday),
            _ => {
                // 数値指定
                if let Ok(n) = s.parse::<i64>() {
                    Ok(DayArg::DaysAgo(n))
                } else {
                    Err(format!("不明な引数: {}", s))
                }
            }
        }
    }
}

impl DayArg {
    pub fn offset(&self) -> i64 {
        match self {
            DayArg::Today => 0,
            DayArg::Yesterday => 1,
            DayArg::DaysAgo(n) => *n,
        }
    }
}
