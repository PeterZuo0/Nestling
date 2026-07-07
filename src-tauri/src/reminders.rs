use chrono::{Duration, Local, NaiveTime, TimeZone, Utc};

#[derive(Debug, PartialEq, Eq)]
pub enum ReminderParseError {
    MissingTime,
    InvalidTime,
}

#[derive(Debug)]
pub struct ParsedReminder {
    pub task: String,
    pub due_at: chrono::DateTime<Utc>,
    pub recurrence: String,
}

pub fn parse_reminder(text: &str) -> Result<ParsedReminder, ReminderParseError> {
    let normalized = text.trim();
    let recurrence = if normalized.contains("每天") || normalized.to_lowercase().contains("daily") {
        "daily"
    } else {
        "once"
    };
    let (hour, minute, time_range) = find_time_expression(normalized)?;

    let mut hour = hour;
    let lower = normalized.to_lowercase();
    if normalized.contains("下午")
        || normalized.contains("晚上")
        || lower.contains("pm")
        || normalized.contains("中午")
    {
        if hour < 12 {
            hour += 12;
        }
    }
    if hour > 23 || minute > 59 {
        return Err(ReminderParseError::InvalidTime);
    }

    let today = Local::now().date_naive();
    let due_time = NaiveTime::from_hms_opt(hour, minute, 0).ok_or(ReminderParseError::InvalidTime)?;
    let mut local_due = Local
        .from_local_datetime(&today.and_time(due_time))
        .single()
        .ok_or(ReminderParseError::InvalidTime)?;
    if local_due < Local::now() && recurrence == "once" {
        local_due += Duration::days(1);
    }

    let task = remove_time_expression(normalized, time_range)
        .replace("提醒我", "")
        .replace("提醒", "")
        .replace("remind me", "")
        .replace("remind", "")
        .replace("每天", "")
        .replace("上午", "")
        .replace("下午", "")
        .replace("晚上", "")
        .replace("中午", "")
        .trim()
        .to_string();

    Ok(ParsedReminder {
        task: if task.is_empty() {
            "处理这件事".to_string()
        } else {
            task
        },
        due_at: local_due.with_timezone(&Utc),
        recurrence: recurrence.to_string(),
    })
}

fn find_time_expression(text: &str) -> Result<(u32, u32, std::ops::Range<usize>), ReminderParseError> {
    let chars = text.char_indices().collect::<Vec<_>>();
    for (index, (byte_index, character)) in chars.iter().enumerate() {
        if !character.is_ascii_digit() {
            continue;
        }

        let mut end_index = index;
        let mut digits = character.to_string();
        while let Some((_, next)) = chars.get(end_index + 1) {
            if next.is_ascii_digit() {
                digits.push(*next);
                end_index += 1;
            } else {
                break;
            }
        }

        let hour = digits.parse::<u32>().map_err(|_| ReminderParseError::InvalidTime)?;
        let mut minute = 0_u32;
        let mut byte_end = byte_index + digits.len();

        let mut separator_index = end_index + 1;
        while let Some((_, next)) = chars.get(separator_index) {
            if next.is_whitespace() {
                separator_index += 1;
            } else {
                break;
            }
        }

        if let Some((separator_byte, separator)) = chars.get(separator_index) {
            if *separator == ':' || *separator == '：' || *separator == '点' {
                byte_end = separator_byte + separator.len_utf8();
                let mut minute_digits = String::new();
                let mut minute_end = separator_index;
                while let Some((minute_byte, next)) = chars.get(minute_end + 1) {
                    if next.is_ascii_digit() {
                        minute_digits.push(*next);
                        byte_end = minute_byte + next.len_utf8();
                        minute_end += 1;
                    } else {
                        break;
                    }
                }
                if !minute_digits.is_empty() {
                    minute = minute_digits
                        .parse::<u32>()
                        .map_err(|_| ReminderParseError::InvalidTime)?;
                }
            }
        }

        if hour <= 24 {
            return Ok((hour, minute, *byte_index..byte_end));
        }
    }
    Err(ReminderParseError::MissingTime)
}

fn remove_time_expression(text: &str, range: std::ops::Range<usize>) -> String {
    let mut output = String::with_capacity(text.len());
    output.push_str(&text[..range.start]);
    output.push_str(&text[range.end..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, Timelike};

    #[test]
    fn parses_once_reminder_with_chinese_hour() {
        let reminder = parse_reminder("提醒我 3 点发消息给 Jack").expect("parse reminder");

        assert_eq!(reminder.task, "发消息给 Jack");
        assert_eq!(reminder.recurrence, "once");
        assert_eq!(reminder.due_at.with_timezone(&Local).hour(), 3);
    }

    #[test]
    fn parses_daily_reminder() {
        let reminder = parse_reminder("每天 9 点站会").expect("parse reminder");

        assert_eq!(reminder.task, "站会");
        assert_eq!(reminder.recurrence, "daily");
        assert_eq!(reminder.due_at.with_timezone(&Local).hour(), 9);
    }

    #[test]
    fn parses_pm_time_as_afternoon() {
        let reminder = parse_reminder("提醒我 下午 3:30 发消息").expect("parse reminder");
        let local_due = reminder.due_at.with_timezone(&Local);

        assert_eq!(local_due.hour(), 15);
        assert_eq!(local_due.minute(), 30);
    }

    #[test]
    fn rejects_missing_time() {
        assert_eq!(
            parse_reminder("提醒我发消息").unwrap_err(),
            ReminderParseError::MissingTime
        );
    }
}
