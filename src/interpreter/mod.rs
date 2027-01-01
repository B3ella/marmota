mod template;
use crate::interpreter::template::CopySection;
use chrono::{DateTime, Datelike, Local, Weekday};

pub fn process_tokens(template: &str, yesterday: &str, date: DateTime<Local>) -> String {
    let mut result = String::new();
    let template = template::parse(template);
    for line in template {
        result += &process_token(&line, yesterday, date);
    }
    result.trim().to_string()
}

fn process_token(
    content: &template::TemplateLine,
    yesterday: &str,
    date: DateTime<Local>,
) -> String {
    match content {
        template::TemplateLine::CopyTasks(section) => copy_tasks(yesterday, section),
        template::TemplateLine::CopyLastDay(section) => get_section_text(section, yesterday),
        template::TemplateLine::ByWeekday(content_by_day) => by_weekday(content_by_day, date),
        template::TemplateLine::OnDate(params) => on_date(&params.date, &params.text, date),
        template::TemplateLine::OnWeekday(params) => on_weekday(params.day, &params.text, date),
        template::TemplateLine::Literal(literal) => literal.clone(),
    }
}

fn copy_tasks(yesterday: &str, current_section: &CopySection) -> String {
    get_section_text(current_section, yesterday)
        .lines()
        .filter(|line| !line.starts_with("- [x]"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn get_section_text(copy: &CopySection, yesterday: &str) -> String {
    let section_text = get_sections(yesterday)
        .into_iter()
        .filter(|x| x.title == copy.start)
        .map(|x| x.body().to_string())
        .collect::<Vec<_>>()
        .join("\n");

    filter_section(trim_blank_lines(&section_text), &copy.dont_copy)
}

fn filter_section(text: &str, dont_copy: &[String]) -> String {
    let mut result = format!("\n{text}\n");

    for section in get_sections(text) {
        if dont_copy.contains(&section.title) {
            let section = format!("\n{}\n", section.content);
            result = result.replacen(&section, "\n", 1);
        }
    }

    trim_blank_lines(&result).to_string()
}

/// Like `trim`, but keeps the indentation of the first line that has text.
fn trim_blank_lines(text: &str) -> &str {
    let mut text = text.trim_end();
    while let Some((line, rest)) = text.split_once('\n') {
        if !line.trim().is_empty() {
            break;
        }
        text = rest;
    }
    text
}

struct Section {
    title: String,
    /// The section's text, heading included.
    content: String,
}

impl Section {
    /// The section's text without its heading line.
    fn body(&self) -> &str {
        self.content.split_once('\n').map_or("", |(_, body)| body)
    }
}

fn get_sections(text: &str) -> Vec<Section> {
    let mut sections = vec![];
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with('#') {
            let title = line.trim_end_matches(['\r', '\n']);
            sections.push(Section {
                title: title.to_string(),
                content: get_section_content(text.get(start..).unwrap_or(""), title),
            });
        }
        start += line.len();
    }
    sections
}

/// `text` starts at the heading `title`.
fn get_section_content(text: &str, title: &str) -> String {
    let header_level = title.find(' ').unwrap_or(0);
    let header = "#".repeat(header_level);
    let end_marker = format!("\n{header} ");

    let end = text.find(&end_marker).unwrap_or(text.len());
    text.get(..end).unwrap_or("").to_string()
}

fn by_weekday(content_by_day: &[String; 7], date: DateTime<Local>) -> String {
    let index = date.weekday().num_days_from_sunday();
    let index = usize::try_from(index).expect("Cannot convert weekday to usize");
    content_by_day.get(index).unwrap_or(&String::new()).clone()
}

fn on_weekday(expected_day: Weekday, text: &str, real_date: DateTime<Local>) -> String {
    if real_date.weekday() == expected_day {
        return text.to_string();
    }
    String::new()
}

fn on_date(expected_date: &template::MonthDay, text: &str, real_date: DateTime<Local>) -> String {
    if real_date.month() == expected_date.month && real_date.day() == expected_date.day {
        return text.to_string();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::fs::File;
    use std::io::Read;

    fn date(year: i32, month: u32, day: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(year, month, day, 12, 0, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn weekday_token_selects_sunday_through_saturday() {
        let expected = [
            (2024, 1, 7, "Sunday"),
            (2024, 1, 8, "Monday"),
            (2024, 1, 9, "Tuesday"),
            (2024, 1, 10, "Wednesday"),
            (2024, 1, 11, "Thursday"),
            (2024, 1, 12, "Friday"),
            (2024, 1, 13, "Saturday"),
        ];

        for (year, month, day, value) in expected {
            assert_eq!(
                by_weekday(
                    &[
                        "Sunday".to_string(),
                        "Monday".to_string(),
                        "Tuesday".to_string(),
                        "Wednesday".to_string(),
                        "Thursday".to_string(),
                        "Friday".to_string(),
                        "Saturday".to_string()
                    ],
                    date(year, month, day)
                ),
                value
            );
        }
    }

    #[test]
    fn process_tokens_replaces_weekday_and_preserves_regular_lines() {
        let output = process_tokens(
            "# Day\n!by_weekday(Sunday;Monday;Tuesday;Wednesday;Thursday;Friday;Saturday)\nKeep this",
            "",
            date(2024, 1, 8),
        );
        assert_eq!(output, "# Day\nMonday\nKeep this");
    }

    #[test]
    fn copy_last_day_copies_the_matching_section_until_the_next_heading() {
        let yesterday = "# Work\n- unfinished\n## Subsection\n# Personal\n- unrelated";

        let output = process_tokens(
            "# Work\n!copy_last_day\n# Personal",
            yesterday,
            date(2024, 1, 8),
        );

        assert_eq!(output, "# Work\n- unfinished\n## Subsection\n# Personal");
    }

    #[test]
    fn copy_tasks_skips_completed_items_but_keeps_open_items() {
        let yesterday = "# Tasks\n- [x] done\n- [ ] pending\n# Other\n- unrelated";
        let output = process_tokens("# Tasks\n!copy_tasks", yesterday, date(2024, 1, 8));
        assert_eq!(output, "# Tasks\n- [ ] pending");
    }
    #[test]
    fn inline_heading_does_not_change_copy_last_day_section() {
        let template = "# Work\nRemember to check # Personal\n!copy_last_day";
        let yesterday = "# Work\nFinish report\n\n# Personal\nBuy groceries";

        assert_eq!(
            process_tokens(template, yesterday, date(2024, 1, 8)),
            "# Work\nRemember to check # Personal\nFinish report"
        );
    }

    #[test]
    fn inline_heading_does_not_change_copy_tasks_section() {
        let template =
            "# Work\r\nCheck café # Personal\r\n!copy_tasks\r\n# Personal\r\n!copy_tasks";
        let yesterday = "# Work\n- [x] completed\n- [ ] report\n# Personal\n- [ ] groceries";

        assert_eq!(
            process_tokens(template, yesterday, date(2024, 1, 8)),
            "# Work\r\nCheck café # Personal\r\n- [ ] report\r\n# Personal\r\n- [ ] groceries"
        );
    }

    #[test]
    fn inline_heading_does_not_create_a_section_before_first_heading() {
        for token in ["!copy_last_day", "!copy_tasks"] {
            let template = format!("Check # Work\n{token}\n# Work\n{token}");
            let yesterday = "# Work\n- [ ] report";

            assert_eq!(
                process_tokens(&template, yesterday, date(2024, 1, 8)),
                "Check # Work\n\n# Work\n- [ ] report"
            );
        }
    }

    #[test]
    fn on_weekday_token_renders_only_on_its_day() {
        let tokens = [
            ("sunday", 7),
            ("monday", 8),
            ("tuesday", 9),
            ("wednesday", 10),
            ("thursday", 11),
            ("friday", 12),
            ("saturday", 13),
        ];
        for (name, day) in tokens {
            let template = format!("!on_{name}(Text)");
            for candidate in 7..=13 {
                let expected = if candidate == day { "Text" } else { "" };
                assert_eq!(
                    process_tokens(&template, "", date(2024, 1, candidate)),
                    expected,
                    "{name} on day {candidate}"
                );
            }
        }
    }

    #[test]
    fn on_date_returns_content_on_date() {
        let template = "!on_date(20/11, test text)";
        let output = process_tokens(template, "test text", date(2024, 11, 20));
        assert_eq!(output, "test text");
    }
    #[test]
    fn on_date_doesnt_return_on_wrong_date() {
        let template = "no text\n!on_date(01/01, test text)";
        let output = process_tokens(template, "", date(2024, 1, 2));
        assert_eq!(output, "no text");
    }
    #[test]
    fn on_full_template() {
        let mut template = String::new();
        let _ = File::open("data/dnt.md")
            .unwrap()
            .read_to_string(&mut template);
        let mut result = String::new();
        let _ = File::open("data/result.md")
            .unwrap()
            .read_to_string(&mut result);
        let output = process_tokens(&template, "", date(2024, 11, 24));
        assert_eq!(output, result.trim());
    }
    #[test]
    fn wont_duplicate_section() {
        let template = "## Section\n!copy_last_day\n### subsection\nsubsection_text";
        let yesterday = "## Section\nthing to copy\n### subsection\nsubsection_text";
        let expected = "## Section\nthing to copy\n### subsection\nsubsection_text";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
    }

    #[test]
    fn subsections_of_a_similar_heading_are_still_copied() {
        for token in ["!copy_last_day", "!copy_tasks"] {
            let template = format!("# Caféteria\n## Breakfast\n\n# Café\n{token}\n## Expenses");
            let yesterday = "# Café\n## Breakfast\nBuy milk\n## Expenses\nR$ 15";
            let expected =
                "# Caféteria\n## Breakfast\n\n# Café\n## Breakfast\nBuy milk\n## Expenses";
            assert_eq!(
                process_tokens(&template, yesterday, date(2024, 11, 24)),
                expected
            );
        }
    }

    fn copy_work_section(yesterday: &str) -> String {
        process_tokens("# work\n!copy_last_day", yesterday, date(2024, 1, 1))
    }

    #[test]
    fn copy_section_keeps_the_heading_text_inside_the_section() {
        let yesterday = "# work\ncheck # work today\n## work\ndone";
        assert_eq!(copy_work_section(yesterday), yesterday);
    }

    #[test]
    fn copy_section_starts_at_the_heading_line() {
        for before in ["## work\nnot this", "notes about # work\nnot this"] {
            let yesterday = format!("{before}\n# work\nthis");
            assert_eq!(copy_work_section(&yesterday), "# work\nthis");
        }
    }

    #[test]
    fn skipped_subsection_is_removed_only_at_its_heading() {
        let template = "# work\n!copy_last_day\n## done";
        let yesterday = "# work\nmove to ## done\n## done";
        let actual = process_tokens(template, yesterday, date(2024, 1, 1));
        assert_eq!(actual, "# work\nmove to ## done\n## done");
    }

    #[test]
    fn repeated_skipped_subsection_is_removed_whole() {
        let template = "# work\n!copy_last_day\n## done";
        let yesterday = "# work\nkeep\n## done\na\n## next\nb\n## done\na\nc";
        let actual = process_tokens(template, yesterday, date(2024, 1, 1));
        assert_eq!(actual, "# work\nkeep\n## next\nb\n## done");
    }

    #[test]
    fn section_with_only_its_heading_has_an_empty_body() {
        assert_eq!(copy_work_section("# work"), "# work");
    }

    #[test]
    fn can_copy_subsection() {
        let template = "## Section\n!copy_last_day";
        let yesterday = "## Section\nthing to copy\n### subsection";
        let expected = "## Section\nthing to copy\n### subsection";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
    }
    #[test]
    fn copy_section_can_deal_with_section_moves() {
        let template = "## First\n!copy_last_day\n## Third\n## Second";
        let yesterday = "## First\ntest\n## Second\n## Third";
        let expected = "## First\ntest\n## Third\n## Second";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
    }
    #[test]
    fn copy_section_can_deal_with_section_inserts() {
        let template = "## First\n!copy_last_day\n## Second\n## Third";
        let yesterday = "## First\ntest\n## Third";
        let expected = "## First\ntest\n## Second\n## Third";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
    }
    #[test]
    fn copy_section_keeps_the_indentation_of_its_first_line() {
        for token in ["!copy_last_day", "!copy_tasks"] {
            for body in [
                "    let a = 42;\n    print(a);",
                "\tlet a = 42;\n\tprint(a);",
            ] {
                let template = format!("# Work\n{token}\n# Next");
                let yesterday = format!("# Work\n\n  \n{body}\n\n# Next");
                assert_eq!(
                    process_tokens(&template, &yesterday, date(2024, 11, 24)),
                    format!("# Work\n{body}\n# Next")
                );
            }
        }
    }

    #[test]
    fn copy_section_keeps_indentation_after_a_skipped_subsection() {
        let template = "# Work\n!copy_last_day\n## Done";
        let yesterday = "# Work\n## Done\na\n## Code\n    b";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            "# Work\n## Code\n    b\n## Done"
        );
    }

    #[test]
    fn doesnt_match_title_subset() {
        let template = "# Café\n!copy_tasks";
        let yesterday = "# Caféteria\nwrong\n\n# Café\n- [ ] keep";
        let expected = "# Café\n- [ ] keep";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
        let template = "# Café\n!copy_tasks";
        let yesterday = "# Caféteria\nwrong\n\n# Café";
        let expected = "# Café";
        assert_eq!(
            process_tokens(template, yesterday, date(2024, 11, 24)),
            expected
        );
    }
}
