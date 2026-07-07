use chrono::{Duration, Local};

pub fn summary_day_label(date: chrono::NaiveDate) -> &'static str {
    summary_day_label_for(Local::now().date_naive(), date)
}

fn summary_day_label_for(today: chrono::NaiveDate, date: chrono::NaiveDate) -> &'static str {
    if date == today {
        "今天"
    } else if date == today - Duration::days(1) {
        "昨天"
    } else {
        "那天"
    }
}

pub fn summary_message(
    date: chrono::NaiveDate,
    top_apps: &[String],
    keywords: &[String],
    last_context: Option<&str>,
) -> String {
    let day_label = summary_day_label(date);
    if top_apps.is_empty() {
        return format!("我还没有记到足够的上下文。等你开始忙起来，我会安静地帮你放好{day_label}。");
    }

    let app_text = top_apps.iter().take(3).cloned().collect::<Vec<_>>().join("、");
    let keyword_text = if keywords.is_empty() {
        "一些工作内容".to_string()
    } else {
        keywords.iter().take(3).cloned().collect::<Vec<_>>().join("、")
    };
    let last_text = last_context.unwrap_or("最后的工作上下文");
    format!(
        "{day_label}大概是这样的一段：你主要停在 {app_text}，窗口里出现过 {keyword_text} 这些线索。最后我记得你停在 {last_text}。我帮你记好了。"
    )
}

pub fn keywords_from_title(title: &str) -> Vec<String> {
    let stop_words = [
        "and", "the", "for", "with", "http", "https", "www", "com", "visual", "studio", "code",
    ];
    title
        .split(|character: char| !character.is_alphanumeric() && character != '-' && character != '_')
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.len() < 4 {
                return None;
            }
            let normalized = trimmed.to_lowercase();
            if stop_words.contains(&normalized.as_str()) {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
        .take(12)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn labels_today_yesterday_and_older_days() {
        let today = NaiveDate::from_ymd_opt(2026, 7, 7).unwrap();

        assert_eq!(summary_day_label_for(today, today), "今天");
        assert_eq!(summary_day_label_for(today, today - Duration::days(1)), "昨天");
        assert_eq!(summary_day_label_for(today, today - Duration::days(2)), "那天");
    }

    #[test]
    fn filters_common_window_title_noise() {
        let keywords = keywords_from_title("Visual Studio Code - Nestling README and http docs");

        assert!(keywords.contains(&"Nestling".to_string()));
        assert!(keywords.contains(&"README".to_string()));
        assert!(!keywords.contains(&"Visual".to_string()));
        assert!(!keywords.contains(&"Studio".to_string()));
        assert!(!keywords.contains(&"Code".to_string()));
        assert!(!keywords.contains(&"http".to_string()));
    }

    #[test]
    fn summary_message_mentions_last_context_without_judgment() {
        let date = Local::now().date_naive();
        let message = summary_message(
            date,
            &["Code".to_string(), "Chrome".to_string()],
            &["Nestling".to_string()],
            Some("Code · src/main.tsx"),
        );

        assert!(message.contains("你主要停在 Code、Chrome"));
        assert!(message.contains("最后我记得你停在 Code · src/main.tsx"));
        assert!(!message.contains("效率"));
        assert!(!message.contains("应该"));
    }
}
