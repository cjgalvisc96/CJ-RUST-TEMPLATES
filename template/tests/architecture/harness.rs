//! The instructions agents and people follow must match the project: every task, link and skill
//! they name exists.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use regex::Regex;

fn markdown_files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            found.push(path);
        }
    }
}

fn documents() -> Vec<PathBuf> {
    let mut found = vec!["AGENTS.md".into(), "README.md".into()];
    markdown_files(Path::new("docs"), &mut found);
    markdown_files(Path::new(".harness"), &mut found);
    found
}

/// The first group of every match.
fn captures(pattern: &str, text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(pattern).unwrap();
    let captures = pattern.captures_iter(text);
    captures.map(|capture| capture[1].to_owned()).collect()
}

#[test]
fn every_task_named_in_the_documents_exists() {
    let mut tasks = captures(r"(?m)^  ([\w:]+):$", &fs::read_to_string("Taskfile.yml").unwrap());
    tasks.insert("help".to_owned()); // an alias of the default task
    for document in documents() {
        let text = fs::read_to_string(&document).unwrap();
        // `task name` in inline code, and "task name" starting a line of a code block.
        let named = captures(r"(?m)(?:`|^)task ([a-z]+(?::[a-z]+)*)", &text);
        let unknown: Vec<_> = named.difference(&tasks).collect();
        assert!(unknown.is_empty(), "{}: no such task: {unknown:?}", document.display());
    }
}

#[test]
fn every_relative_link_resolves() {
    for document in documents() {
        let text = fs::read_to_string(&document).unwrap();
        let links = captures(r"\]\(([^)#\s]+)", &text);
        let directory = document.parent().unwrap();
        for link in links.iter().filter(|link| !link.contains(':')) {
            assert!(directory.join(link).exists(), "{}: broken link: {link}", document.display());
        }
    }
}

#[test]
fn every_skill_and_agent_is_named_after_its_file() {
    let entries = |directory: &str| {
        let entries = fs::read_dir(directory).unwrap();
        entries.map(|entry| entry.unwrap().path()).collect::<Vec<_>>()
    };
    let skills = entries(".harness/skills").into_iter().map(|path| path.join("SKILL.md"));
    let agents = entries(".harness/agents");
    assert!(!agents.is_empty());
    for path in skills.chain(agents.iter().cloned()) {
        let named = if path.ends_with("SKILL.md") { path.parent().unwrap() } else { &path };
        let name = named.file_stem().unwrap().to_str().unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let header = text.split("---").nth(1).unwrap();
        assert!(header.contains(&format!("\nname: {name}\n")), "{}", path.display());
        assert!(header.contains("\ndescription:"), "{}", path.display());
    }
}

#[test]
fn tool_specific_files_link_to_the_harness() {
    for link in ["CLAUDE.md", ".claude/rules", ".claude/skills", ".claude/agents", ".claude/commands"] {
        assert!(Path::new(link).is_symlink(), "{link} is a link");
        assert!(Path::new(link).exists(), "{link} points to something");
    }
}
