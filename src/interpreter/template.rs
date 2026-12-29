use chrono::Weekday;
use logos::{Lexer, Logos};
pub type TemplateLine = Token;

type Template = Vec<TemplateLine>;

#[derive(Debug, PartialEq, Eq)]
pub struct MonthDay {
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OnDate {
    pub date: MonthDay,
    pub text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OnWeekday {
    pub day: Weekday,
    pub text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CopySection {
    pub start: String,
    pub end: String,
    pub dont_copy: Vec<String>,
}

#[derive(Logos, Debug, PartialEq, Eq)]
#[logos(extras = String)]
pub enum Token {
    #[regex(r"!copy_last_day", copy_callback)]
    CopyLastDay(CopySection),
    #[regex(r"!copy_tasks", copy_callback)]
    CopyTasks(CopySection),
    #[regex(
        r"!by_weekday(\ |\t|\n|\r)*\(([^;\(\)]*;){6}([^;\(\)]*;?)(\ |\t|\n|\r)*\)",
        by_weekday
    )]
    ByWeekday([String; 7]),
    #[regex(r"!on_date(\ |\t|\n|\r)*\(\d{1,2}\/\d{1,2},.*?\)", on_date)]
    OnDate(OnDate),
    #[regex(
        r"!on_(sunday|monday|tuesday|wednesday|thursday|friday|saturday)\([^)]*\)",
        on_weekday
    )]
    OnWeekday(OnWeekday),
    #[regex(r"#+\ .+?\n", header_callback)]
    #[regex(r".|\n", |lex| lex.slice().to_string())]
    Literal(String),
}

fn copy_callback(lex: &Lexer<Token>) -> CopySection {
    let start = lex.extras.clone();
    let header_end = start.find(' ').unwrap_or(0);
    let end = "\n".to_string() + start.get(..=header_end).unwrap_or("#");
    let dont_copy = vec![];
    CopySection {
        start,
        end,
        dont_copy,
    }
}

fn header_callback(lex: &mut Lexer<Token>) -> String {
    lex.extras = lex.slice().trim().to_string();
    lex.slice().to_string()
}

fn by_weekday(lex: &Lexer<Token>) -> [String; 7] {
    let Ok(result) = get_content_between_parentheses(lex.slice()) else {
        println!("could not parse by_weekday token, returning empty array");
        return [const { String::new() }; 7];
    };
    let content_by_day: Vec<String> = result
        .split(';')
        .map(str::trim)
        .map(std::string::ToString::to_string)
        .collect::<Vec<String>>()
        .get(0..7)
        .expect("Expected 7 days")
        .to_vec();
    let content_by_day: [String; 7] = content_by_day.try_into().expect("Expected 7 days");
    content_by_day
}

fn on_weekday(lex: &Lexer<Token>) -> OnWeekday {
    let slice = lex.slice();
    let (name, rest) = slice
        .strip_prefix("!on_")
        .and_then(|s| s.split_once('('))
        .expect("on_weekday token has the form !on_<weekday>(text)");
    let day = match name {
        "sunday" => Weekday::Sun,
        "monday" => Weekday::Mon,
        "tuesday" => Weekday::Tue,
        "wednesday" => Weekday::Wed,
        "thursday" => Weekday::Thu,
        "friday" => Weekday::Fri,
        _ => Weekday::Sat,
    };
    OnWeekday {
        day,
        text: rest.trim_end_matches(')').trim().to_string(),
    }
}

fn on_date(lex: &Lexer<Token>) -> OnDate {
    let Ok(result) = get_content_between_parentheses(lex.slice()) else {
        println!("could not parse on_date token. returning impossible date instead");
        return OnDate {
            date: MonthDay { month: 0, day: 0 },
            text: String::new(),
        };
    };
    // Fall back to an impossible date (which never matches) instead of
    // panicking when the date cannot be read, e.g. non-ASCII digits.
    let impossible = || OnDate {
        date: MonthDay { month: 0, day: 0 },
        text: String::new(),
    };
    let Some((date_expected, text)) = result.split_once(',') else {
        println!("could not parse on_date token. returning impossible date instead");
        return impossible();
    };
    let Some((day, month)) = date_expected.trim().split_once('/') else {
        println!("could not parse on_date token. returning impossible date instead");
        return impossible();
    };
    let (Ok(month), Ok(day)) = (month.parse::<u32>(), day.parse::<u32>()) else {
        println!("could not parse on_date token. returning impossible date instead");
        return impossible();
    };
    OnDate {
        date: MonthDay { month, day },
        text: text.trim().to_string(),
    }
}

pub fn parse(template: &str) -> Template {
    let tokens = Token::lexer(template);
    let consolidated = consolidate_literal(tokens);
    update_tokens(consolidated, template)
}

fn update_tokens(template: Template, template_str: &str) -> Template {
    let mut result = vec![];
    for token in template {
        match token {
            Token::CopyLastDay(copy) => {
                result.push(Token::CopyLastDay(update_copy(copy, template_str)));
            }
            Token::CopyTasks(copy) => {
                result.push(Token::CopyTasks(update_copy(copy, template_str)));
            }
            _ => result.push(token),
        }
    }
    result
}

fn update_copy(copy: CopySection, template: &str) -> CopySection {
    let Some(start) = template.find(&copy.start) else {
        println!("Couldnt find section start on template somehow. This line should never trigger");
        return copy;
    };
    let start = start + copy.start.len();
    let end = template
        .get(start..)
        .unwrap_or("")
        .find(&copy.end)
        .map_or(template.len(), |v| v + start);
    let section = &template.get(start..end).unwrap_or("");
    let subsections = section
        .lines()
        .filter(|x| x.starts_with('#'))
        .map(std::string::ToString::to_string)
        .collect();
    CopySection {
        start: copy.start,
        end: copy.end,
        dont_copy: subsections,
    }
}

fn consolidate_literal(tokens: Lexer<'_, Token>) -> Template {
    let mut result = vec![];
    let mut literal_buffer = String::new();
    for token in tokens.flatten() {
        if let Token::Literal(literal) = token {
            literal_buffer += &literal;
            continue;
        }
        if !literal_buffer.is_empty() {
            result.push(Token::Literal(literal_buffer.clone()));
            literal_buffer.clear();
        }
        result.push(token);
    }
    if !literal_buffer.is_empty() {
        result.push(Token::Literal(literal_buffer));
    }
    result
}

fn get_content_between_parentheses(line: &str) -> Result<String, &'static str> {
    let Some(start_bytes) = line.find('(') else {
        return Err("No opening brackets found");
    };
    let Some(end_bytes) = line.find(')') else {
        return Err("No closing brackets found");
    };
    line.get(start_bytes + 1..end_bytes).map_or(
        Err("Could not slice content between parentheses"),
        |value| Ok(value.to_string()),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Read;

    #[test]
    fn content_between_parenthesis() {
        assert_eq!(
            get_content_between_parentheses("teste(test)teste"),
            Ok("test".to_string())
        );
        assert!(get_content_between_parentheses("teste(test teste").is_err());
        assert!(get_content_between_parentheses("teste test)teste").is_err());
    }

    #[test]
    fn can_parse_by_weekday() {
        let expected = vec![Token::ByWeekday([
            "1".to_string(),
            "2".to_string(),
            "3".to_string(),
            "4".to_string(),
            "5".to_string(),
            "6".to_string(),
            "7".to_string(),
        ])];
        parse("!by_weekday()S;M;T;W;T;F;S)"); // should not panic
        assert_eq!(parse("!by_weekday(1;2;3;4;5;6;7)"), expected);
        let expected = vec![
            Token::ByWeekday([
                "S".to_string(),
                "M".to_string(),
                "T".to_string(),
                "W".to_string(),
                "T".to_string(),
                "F".to_string(),
                "S".to_string(),
            ]),
            Token::Literal("\nmeeting (noon)".to_string()),
        ];
        assert_eq!(
            parse("!by_weekday(S;M;T;W;T;F;S)\nmeeting (noon)"),
            expected
        );
    }
    #[test]
    fn can_parse_copy_last_day() {
        let expected = vec![
            Token::Literal("# sec\n".to_string()),
            Token::CopyLastDay(CopySection {
                start: "# sec".to_string(),
                end: "\n# ".to_string(),
                dont_copy: vec![],
            }),
        ];
        assert_eq!(parse("# sec\n!copy_last_day"), expected);
    }

    #[test]
    fn can_parse_copy_tasks() {
        let expected = vec![
            Token::Literal("# sec\n".to_string()),
            Token::CopyTasks(CopySection {
                start: "# sec".to_string(),
                end: "\n# ".to_string(),
                dont_copy: vec![],
            }),
        ];
        assert_eq!(parse("# sec\n!copy_tasks"), expected);
    }
    #[test]
    fn can_parse_on_date() {
        let expected = Token::OnDate(OnDate {
            date: MonthDay { month: 11, day: 20 },
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_date(20/11, test)"), vec![expected]);

        let expected = Token::OnDate(OnDate {
            date: MonthDay { month: 11, day: 20 },
            text: "17:00 - dentista".to_string(),
        });
        assert_eq!(parse("!on_date(20/11, 17:00 - dentista)"), vec![expected]);
    }
    #[test]
    fn on_date_with_non_ascii_digits_does_not_panic() {
        // The regex \d also matches non-ASCII digits such as Arabic-Indic
        // digits, which u32::parse rejects.
        let expected = Token::OnDate(OnDate {
            date: MonthDay { month: 0, day: 0 },
            text: String::new(),
        });
        assert_eq!(parse("!on_date(١٢/٠٣,test)"), vec![expected]);
    }
    #[test]
    fn can_parse_on_weekday() {
        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Sun,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_sunday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Mon,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_monday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Tue,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_tuesday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Wed,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_wednesday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Thu,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_thursday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Fri,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_friday(test)"), vec![expected]);

        let expected = Token::OnWeekday(OnWeekday {
            day: Weekday::Sat,
            text: "test".to_string(),
        });
        assert_eq!(parse("!on_saturday(test)"), vec![expected]);
    }
    #[test]
    fn can_parse_literal() {
        let expected = vec![Token::Literal("Literal".to_string())];
        assert_eq!(parse("Literal"), expected);
    }
    #[test]
    fn on_full_template() {
        let mut template = String::new();
        let _ = File::open("data/dnt.md")
            .unwrap()
            .read_to_string(&mut template);
        let output = parse(&template);
        let expected = vec![
            Token::Literal("## Quotes\n".to_string()),
            Token::CopyLastDay(CopySection {
                start: "## Quotes".to_string(),
                end: "\n## ".to_string(),
                dont_copy: vec![],
            }),
            Token::Literal("\n## Plans\n".to_string()),
            Token::CopyLastDay(CopySection {
                start: "## Plans".to_string(),
                end: "\n## ".to_string(),
                dont_copy: vec![],
            }),
            Token::Literal("\n".to_string()),
            Token::OnDate(OnDate {
                date: MonthDay { month: 9, day: 28 },
                text: "meu Aniversário de programadora".to_string(),
            }),
            Token::Literal("\n".to_string()),
            Token::OnDate(OnDate {
                date: MonthDay { month: 3, day: 12 },
                text: "checkup".to_string(),
            }),
            Token::Literal("\n".to_string()),
            Token::OnDate(OnDate {
                date: MonthDay { month: 11, day: 24 },
                text: "test".to_string(),
            }),
            Token::Literal("\n## Get a job\n".to_string()),
            Token::ByWeekday([
                String::new(),
                "- [ ] Linkedin post".to_string(),
                "- [ ] Atualizar site".to_string(),
                "- [ ] Github update".to_string(),
                "- [ ] Atualizar currículo".to_string(),
                "- [ ] Revisar meus esforços da semana".to_string(),
                String::new(),
            ]),
            Token::Literal("\n".to_string()),
            Token::CopyTasks(CopySection {
                start: "## Get a job".to_string(),
                end: "\n## ".to_string(),
                dont_copy: vec!["### Esforços da semana".to_string()],
            }),
            Token::Literal("\n### Esforços da semana\n## Cronograma\n".to_string()),
            Token::OnDate(OnDate {
                date: MonthDay { month: 11, day: 20 },
                text: "17:00 - dentista".to_string(),
            }),
            Token::Literal("\n".to_string()),
            Token::OnDate(OnDate {
                date: MonthDay { month: 12, day: 1 },
                text: "amanhã 7:30 tirar os pontos da tiramisu".to_string(),
            }),
            Token::Literal("\n".to_string()),
            Token::ByWeekday([
                String::new(),
                String::new(),
                String::new(),
                "aula de violão às 16:00".to_string(),
                String::new(),
                String::new(),
                String::new(),
            ]),
            Token::Literal("\n## Habit tracker\n- [ ] Open notes\n".to_string()),
            Token::ByWeekday([
                "- [ ] long run".to_string(),
                "- [ ] short run".to_string(),
                String::new(),
                String::new(),
                "- [ ] long run".to_string(),
                "- [ ] Arrumar quarto".to_string(),
                "- [ ] short run".to_string(),
            ]),
            Token::Literal("\n## Qual a MVA do dia\n".to_string()),
            Token::CopyTasks(CopySection {
                start: "## Qual a MVA do dia".to_string(),
                end: "\n## ".to_string(),
                dont_copy: vec![],
            }),
            Token::Literal("\n## Tasks\n".to_string()),
            Token::CopyTasks(CopySection {
                start: "## Tasks".to_string(),
                end: "\n## ".to_string(),
                dont_copy: vec![],
            }),
            Token::Literal("\n## Diary\n".to_string()),
        ];
        for i in 0..expected.len() {
            assert_eq!(output[i], expected[i]);
        }
        assert_eq!(output.len(), expected.len());
    }
}
