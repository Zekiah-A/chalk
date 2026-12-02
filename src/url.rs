// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Zekiah-A

use super::*;
use regex::Regex;

#[derive(Default)]
struct Request<'a> {
    course: Option<&'a str>,
    path: Vec<&'a str>,
    week: Option<Regex>,
}

impl<'a> Request<'a> {
    fn parse(args: &'a [String]) -> Result<Self> {
        let mut request = Self::default();
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let value = args
                .next()
                .filter(|value| !value.trim().is_empty() && !value.starts_with("--"))
                .with_context(|| format!("{flag} requires a value"))?;
            match flag.as_str() {
                "--course" if request.course.is_none() => request.course = Some(value),
                "--path" => request.path.push(value),
                "--week" if request.week.is_none() => request.week = Some(week_pattern(value)?),
                _ => bail!("Unknown or repeated URL option: {flag}"),
            }
        }
        ensure!(
            request.course.is_some() || (request.path.is_empty() && request.week.is_none()),
            "--path and --week require --course"
        );
        Ok(request)
    }
}

pub(super) fn print(args: &[String]) -> Result<()> {
    let request = Request::parse(args)?;
    configure_site(&[])?;
    let Some(query) = request.course else {
        println!("{}/ultra/course", base());
        return Ok(());
    };
    let cookies: Vec<Cookie> = serde_json::from_slice(
        &fs::read(state_dir().join("session.json")).context("Run `chalk login` first")?,
    )?;
    let client = client(&cookies)?;
    let courses = enrolled_courses(&client)?;
    let course = find_course(&courses, query)?;
    let url = resolve(&client, course, request.path, request.week)?;
    println!("{url}");
    Ok(())
}

pub(super) fn resolve(
    client: &Client,
    course: &str,
    path: Vec<&str>,
    week: Option<Regex>,
) -> Result<String> {
    let children = |parent: &str| content_children(client, course, parent);
    let mut item = None;
    for title in path {
        let parent = parent_id(item.as_ref())?;
        let matches = children(parent)?.into_iter().filter(|item| {
            item["title"]
                .as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(title))
        });
        item = Some(unique(matches, &format!("Content titled {title:?}"))?);
    }
    if let Some(pattern) = week {
        let parent = parent_id(item.as_ref())?;
        item = Some(find_week(parent, &pattern, children)?);
    }
    outline_url(course, item.as_ref())
}

pub(super) fn outline_url(course: &str, item: Option<&Value>) -> Result<String> {
    let outline = format!("{}/ultra/courses/{course}/outline", base());
    let Some(item) = item else {
        return Ok(outline);
    };
    if is_document(item) {
        return content_url(item, course);
    }
    // Ultra uses these parameters to show a specific result in course content search.
    let id = parent_id(Some(item))?;
    let title = item["title"].as_str().context("Content has no title")?;
    let mut url = Url::parse(&outline)?;
    url.query_pairs_mut()
        .append_pair("search", &title.replace('~', "~~").replace('/', "~2F"))
        .append_pair("searchedContentId", id);
    Ok(url.into())
}

fn unique<T>(mut matches: impl Iterator<Item = T>, description: &str) -> Result<T> {
    let first = matches
        .next()
        .with_context(|| format!("{description} did not match any entries"))?;
    ensure!(
        matches.next().is_none(),
        "{description} matched more than one entry"
    );
    Ok(first)
}

fn parent_id(item: Option<&Value>) -> Result<&str> {
    match item {
        None => Ok("ROOT"),
        Some(item) => item["id"].as_str().context("Content has no ID"),
    }
}

fn find_course<'a>(courses: &'a [Value], query: &str) -> Result<&'a str> {
    let fields = ["id", "courseId", "name", "displayName"];
    let description = format!("Course {query:?}");
    let mut exact = courses
        .iter()
        .filter(|course| {
            fields.iter().any(|field| {
                course[field]
                    .as_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case(query))
            })
        })
        .peekable();
    let course = if exact.peek().is_some() {
        unique(exact, &description)?
    } else {
        let pattern = term_pattern(&regex::escape(query))?;
        let matches = courses.iter().filter(|course| {
            fields[1..].iter().any(|field| {
                course[field]
                    .as_str()
                    .is_some_and(|name| pattern.is_match(name))
            })
        });
        unique(matches, &description)?
    };
    course["id"].as_str().context("Course has no ID")
}

fn term_pattern(body: &str) -> Result<Regex> {
    Ok(Regex::new(&format!(
        r"(?i)(?:^|[^a-z0-9]){body}(?:$|[^a-z0-9])"
    ))?)
}

pub(super) fn week_pattern(value: &str) -> Result<Regex> {
    if let Ok(number) = value.parse::<u8>()
        && number <= 99
    {
        return term_pattern(&format!(r"(?:week|wk|w)[ ._-]*0*{number}"));
    }
    let date = Regex::new(r"^([0-9]{4})-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$")?;
    let parts = date
        .captures(value)
        .context("--week requires a week number or YYYY-MM-DD")?;
    let year = &parts[1];
    let month = parts[2].trim_start_matches('0');
    let day = parts[3].trim_start_matches('0');
    let short_year = &year[2..];
    term_pattern(&format!(
        r"(?:{year}[-_./]0?{month}[-_./]0?{day}|0?{day}[-_./]0?{month}[-_./](?:{year}|{short_year}))"
    ))
}

fn find_week(
    parent: &str,
    pattern: &Regex,
    mut children: impl FnMut(&str) -> Result<Vec<Value>>,
) -> Result<Value> {
    let mut folders = vec![parent.to_owned()];
    let mut visited = HashSet::new();
    let mut matches = Vec::new();
    let mut documents = Vec::new();
    while let Some(parent) = folders.pop() {
        if !visited.insert(parent.clone()) {
            continue;
        }
        ensure!(visited.len() <= 10000, "Content tree exceeded safety limit");
        for item in children(&parent)? {
            let matches_week = item["title"]
                .as_str()
                .is_some_and(|title| pattern.is_match(title));
            if is_document(&item) {
                if matches_week {
                    documents.push(item);
                }
            } else if is_container(&item) {
                if matches_week {
                    matches.push(item);
                } else {
                    let id = item["id"].as_str().context("Missing folder ID")?;
                    folders.push(id.to_owned());
                }
            }
        }
    }
    if matches.is_empty() {
        matches = documents;
    }
    unique(matches.into_iter(), "Week")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_codes_match_complete_terms() {
        let courses = [
            json!({"id":"_1_1","courseId":"CMP-6058A-26-SEM1-A"}),
            json!({"id":"_2_1","courseId":"CMP-6058-26-SEM1-A"}),
        ];
        assert_eq!(find_course(&courses, "cmp-6058").unwrap(), "_2_1");
        assert!(find_course(&courses[..1], "CMP-6058").is_err());
    }

    #[test]
    fn resolves_nested_week_folders_and_rejects_ambiguous_matches() {
        let folder =
            |id, title| json!({"id":id,"title":title,"contentHandler":"resource/x-bb-folder"});
        let week = folder("_2_1", "Sem 1 - Week 2: React Basics");
        let pattern = week_pattern("2").unwrap();
        let result = find_week("ROOT", &pattern, |parent| {
            Ok(match parent {
                "ROOT" => vec![folder("_1_1", "Learning Materials")],
                "_1_1" => vec![week.clone(), folder("_10_1", "Week 20")],
                _ => Vec::new(),
            })
        })
        .unwrap();
        assert_eq!(result, week);
        assert!(
            find_week("ROOT", &pattern, |_| {
                Ok(vec![week.clone(), folder("_3_1", "Week 2 - Lab")])
            })
            .is_err()
        );
    }

    #[test]
    fn dated_week_matches_calendar_date_in_either_local_order() {
        let date = week_pattern("2026-10-01").unwrap();
        assert!(date.is_match("Class 1/10/26"));
        assert!(date.is_match("2026-10-01 – Slides"));
        assert!(!date.is_match("Class 11/10/26"));
    }

    #[test]
    fn folder_url_targets_the_selected_content_in_the_outline() {
        let folder = json!({
            "id":"_2_1",
            "title":"Week 2 / React + TypeScript",
            "contentHandler":"resource/x-bb-folder",
        });
        let url = outline_url("_1_1", Some(&folder)).unwrap();
        let url = Url::parse(&url).unwrap();
        assert_eq!(url.path(), "/ultra/courses/_1_1/outline");
        assert_eq!(
            url.query_pairs().collect::<Vec<_>>(),
            [
                ("search".into(), "Week 2 ~2F React + TypeScript".into()),
                ("searchedContentId".into(), "_2_1".into()),
            ],
        );
    }
}
