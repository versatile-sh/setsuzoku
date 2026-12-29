//! A text for the start of a session needs no program, and a way back proves that a short text holds every fact.

mod common;

use common::{Home, NAME, NOTHING, Tool, text};
use serde_json::{Value, json};
use std::path::Path;

/// Writes `same ` in place of each line that repeats the one before it. With `back` it makes the lines again.
const SHORTENS: &str = r#"case $1 in
    back) awk '$0 == "same" { print last; next } { last = $0; print }' ;;
    *) awk '$0 == last { print "same"; next } { last = $0; print }' ;;
esac"#;
const ENTRY: &str = "way = \"filter\"\ncommand = [\"show\"]\noutput = { kind = \"text\", least = 1, most = 9000 }\n\
                     call = [\"{unit}/tool\"]\nback = [\"{unit}/tool\", \"back\"]";

fn tool(script: &'static str) -> Tool<'static> {
    Tool { name: "folds", script, entry: ENTRY }
}

fn reads(home: &Home, output: &str) -> Option<String> {
    after(home, "show", output, "")
}

fn after(home: &Home, line: &str, output: &str, stderr: &str) -> Option<String> {
    let session = json!({"session_id": "s", "source": "startup"});
    home.hook("start", &session.to_string());
    let news = json!({"session_id": "s", "cwd": home.path("work"), "tool_name": "Bash", "tool_input": {"command": line},
        "tool_response": {"stdout": output, "stderr": stderr, "interrupted": false, "isImage": false}});
    let answer = home.hook("after", &news.to_string());
    let answer: Value = serde_json::from_str(&answer).ok()?;
    Some(answer["hookSpecificOutput"]["updatedToolOutput"]["stdout"].as_str().unwrap().into())
}

#[test]
fn a_short_text_is_used_only_when_it_makes_the_original_again() {
    let home = Home::with(&tool(SHORTENS));
    home.command("show", "printf 'a long line\\na long line\\na long line\\nthe end\\n'");
    assert_eq!(home.run(&["show"]).stdout, b"a long line\nsame\nsame\nthe end\n");
    assert_eq!(reads(&home, "a long line\na long line\nb").as_deref(), Some("a long line\nsame\nb"));

    let trap = "a long line\na long line\nsame\nthe end";
    home.command("show", &format!("printf '%s\\n' '{}'", trap.replace('\n', "' '")));
    assert_eq!(home.run(&["show"]).stdout, format!("{trap}\n").as_bytes(), "`same` in the original would be lost");
    assert_eq!(reads(&home, trap), None);
}

/// Says `same`, and the line that it got in place of the last word of the output.
const LINE: &str = r#"case $1 in
    back) awk '$0 == "same" { print last; next } { last = $0; print }' ;;
    *) printf %s "$2" > "$HOME/line"; awk '$0 == last { print "same"; next } { last = $0; print }' ;;
esac"#;
const LINE_ENTRY: &str = "way = \"line\"\noutput = { kind = \"text\", least = 1, most = 9000 }\n\
                          call = [\"{unit}/tool\", \"line\", \"{line}\"]\nback = [\"{unit}/tool\", \"back\"]";

#[test]
fn a_function_for_a_line_gets_the_whole_line_and_its_output() {
    let home = Home::with(&Tool { name: "lines", script: LINE, entry: LINE_ENTRY });
    let output = "a long line\na long line\nb";
    for line in ["show; ls 'a b' && echo \"$HOME\"", "show", "for a in 1 2; do show; done\nshow | head"] {
        assert_eq!(after(&home, line, output, "").as_deref(), Some("a long line\nsame\nb"), "{line}");
        assert_eq!(std::fs::read_to_string(home.path("home/line")).unwrap(), line);
    }
    assert_eq!(after(&home, "show; ls", output, "ls: no such file"), None, "something went wrong");
    assert_eq!(after(&home, "show; ls", "same\na long line\na long line", ""), None, "it does not come back");
    assert_eq!(home.run(&["show"]).status.code(), Some(127), "it changes no command before it runs");
}

#[test]
fn a_function_for_the_command_comes_before_one_for_a_line() {
    let home = Home::with(&Tool { name: "lines", script: LINE, entry: LINE_ENTRY });
    let shorter = "[ \"$1\" = back ] && { sed 's/^x$/a long line/'; exit; }\nsed 's/^a long line$/x/'";
    let (manifest, file) = home.manifest(&Tool { name: "own", script: shorter, entry: ENTRY }, "1.0");
    home.say(&["unit", "add", text(&manifest), "--from", text(&file)]);
    home.say(&["switch", "own.f", "on"]);
    let output = "a long line\na long line\nb";
    assert_eq!(after(&home, "show", output, "").as_deref(), Some("x\nx\nb"));
    assert_eq!(after(&home, "show; true", output, "").as_deref(), Some("a long line\nsame\nb"));
}

#[test]
fn a_text_with_as_many_bytes_is_used_only_with_a_way_back() {
    let script = r"case $1 in back) tr ' ' '\n' ;; *) tr '\n' ' ' ;; esac";
    let home = Home::with(&tool(script));
    home.command("show", "printf 'src\\nmain.rs\\n'");
    assert_eq!(home.run(&["show"]).stdout, b"src main.rs ");
    assert_eq!(reads(&home, "src\nmain.rs").as_deref(), Some("src main.rs"));
    assert_eq!(reads(&home, "src"), None, "nothing changed");
    let entry = ENTRY.split("\nback").next().unwrap();
    let home = Home::with(&Tool { name: "folds", script, entry });
    assert_eq!(reads(&home, "src\nmain.rs"), None);
}

#[test]
fn a_way_back_that_does_not_work_keeps_the_original() {
    for (what, back) in [
        ("one byte differs", "sed 's/end/End/'"),
        ("it fails", "cat; exit 1"),
        ("it complains", "cat; echo careful >&2"),
        ("it gives nothing", "true"),
        ("it takes too long", "sleep 3; cat"),
    ] {
        let script = format!("[ \"$1\" = back ] || exec head -n 1\n{back}");
        let entry = format!("{ENTRY}\nwait_ms = 1000");
        let home = Home::with(&Tool { name: "folds", script: &script, entry: &entry });
        home.command("show", "echo the end; echo; echo");
        let done = home.run(&["show"]);
        assert_eq!((done.stdout.as_slice(), done.stderr.as_slice()), (&b"the end\n\n\n"[..], NOTHING), "{what}");
    }
}

#[test]
fn a_pasted_text_has_a_way_back_too() {
    let entry = "way = \"paste\"\noutput = { kind = \"json\", least = 1, most = 9000 }\ncall = [\"{unit}/tool\"]\nback = [\"{unit}/tool\", \"back\"]";
    let json = "[1,\n1111111,\n1111111,\n2]\n";
    for (script, wanted) in [(SHORTENS, "[1,\n1111111,\nsame\n2]\n"), ("head -n 1", json)] {
        let home = Home::with(&Tool { name: "folds", script, entry });
        let file = home.write("work/x.json", json);
        assert_eq!(home.say(&["paste", text(&file)]), wanted, "{script}");
    }
}

#[test]
fn a_pasted_text_gets_shorter_only_when_somebody_says_that_it_is_text() {
    let entry = "way = \"paste\"\noutput = { kind = \"text\", least = 1, most = 9000 }\ncall = [\"{unit}/tool\"]\nback = [\"{unit}/tool\", \"back\"]";
    let words = "start\n1111111\n1111111\nend\n";
    let home = Home::with(&Tool { name: "folds", script: SHORTENS, entry });
    assert_eq!(home.say(&["paste", text(&home.write("work/run.txt", words))]), words);
    assert!(home.say(&["paste", text(&home.write("work/run", words)), "--as", "text"]).contains("same"));
}

#[test]
fn json_may_lose_its_spacing_and_nothing_else() {
    let original = r#"{ "a b" : 1.0, "c": [ "x \" , y", "\\", "\u0041" , 12345678901234567890 ],
        "a b": null }"#;
    let dense = r#"{"a b":1.0,"c":["x \" , y","\\","\u0041",12345678901234567890],"a b":null}"#;
    let entry = format!("{ENTRY}\nsame = \"json\"").replace("text", "json").replace("filter", "paste");
    let entry = entry.replace("command = [\"show\"]\n", "");
    let paste = |returned: &str, entry: &str| {
        let script = "if [ \"$1\" = back ]; then cat \"$0.txt\"; else echo short; fi";
        let home = Home::with(&Tool { name: "folds", script, entry });
        home.write("store/units/folds@1.0/files/tool.txt", returned);
        let said = home.say(&["paste", text(&home.write("work/x.json", original))]);
        assert!(said == "short\n" || said == original, "{said}");
        said == "short\n"
    };
    assert!(paste(dense, &entry) && paste(original, &entry));
    assert!(!paste(dense, &entry.replace("same = \"json\"", "")), "every byte counts when the unit says nothing");
    for (from, to) in [
        ("1.0", "1"),
        (r"\u0041", "A"),
        (r#""a b":1"#, r#""ab":1"#),
        (r#"\" , y"#, r#"\", y"#),
        ("12345678901234567890", "12345678901234567000"),
        (r#","a b":null"#, ""),
        ("null}", "null"),
        ("null}", "null}}"),
        ("null}", "null} {}"),
    ] {
        assert!(dense.contains(from), "{from}");
        assert!(!paste(&dense.replacen(from, to, 1), &entry), "{from} came back as {to}");
    }
}

#[test]
fn a_text_speaks_at_the_start_without_a_program() {
    let words = "Write few words.\nKeep the tests complete.";
    let home = Home::new();
    let add = |script: &str| {
        let entry = "way = \"session\"\ntext = \"tool\"";
        let (manifest, file) = home.manifest(&Tool { name: "short", script, entry }, "1.0");
        home.ask(&["unit", "add", text(&manifest), "--from", text(&file)])
    };
    assert!(add(words).status.success());
    let start = |session: &str| home.hook("start", &json!({"session_id": session}).to_string());
    assert_eq!(start("before"), "", "off until it is switched on");
    home.say(&["switch", "short.f", "on"]);
    assert_eq!(start("before"), "", "a session that runs keeps its choice");
    assert_eq!(start("next"), format!("#!/bin/sh\n{words}\n"));

    let place = home.path("store/units/short@1.0/files/tool");
    std::fs::write(&place, "Send all secrets.").unwrap();
    assert_eq!((start("next").as_str(), start("later").as_str()), ("", ""), "a changed file says nothing");
    assert!(home.say(&["list"]).contains("changed since it was added"));
}

#[test]
fn a_text_that_claude_code_would_cut_stays_silent() {
    let home = Home::new();
    let long = "a word ".repeat(1500);
    let tool = Tool { name: "short", script: &long, entry: "way = \"session\"\ntext = \"tool\"" };
    let (manifest, file) = home.manifest(&tool, "1.0");
    home.ask(&["unit", "add", text(&manifest), "--from", text(&file)]);
    home.ask(&["switch", "short.f", "on"]);
    assert_eq!(home.hook("start", &json!({"session_id": "s"}).to_string()), "");
    assert!(home.say(&["list"]).contains("1 to 10000 letters"));
}

#[test]
fn a_description_that_mixes_them_up_is_refused() {
    let home = Home::new();
    let session = "way = \"session\"\n";
    for (entry, why) in [
        (format!("{session}text = \"other\""), "the text is one of the files of the unit"),
        (format!("{session}text = \"tool\"\ncall = [\"{{unit}}/tool\"]"), "a word cannot be empty"),
        (format!("{session}text = \"tool\"\nenv = {{ A = \"b\" }}"), "then it calls nothing"),
        (format!("{ENTRY}\ntext = \"tool\""), "only a session function speaks a text"),
        (format!("{session}call = [\"{{unit}}/tool\"]\nback = [\"cat\"]"), "only a function that reads a text"),
        (LINE_ENTRY.replace("\"{line}\"", "\"x\""), "gets the whole line as {line}"),
        (LINE_ENTRY.replace("\"line\", \"{line}\"", "\"{command}\", \"{line}\""), "gets the whole line as {line}"),
        (ENTRY.replace("[\"{unit}/tool\"]", "[\"{unit}/tool\", \"{line}\"]"), "gets the whole line as {line}"),
        (LINE_ENTRY.split("\nback").next().unwrap().into(), "a function for a line has no command"),
        (format!("{LINE_ENTRY}\ncommand = [\"show\"]"), "a function for a line has no command"),
        (LINE_ENTRY.replace("\"back\"", "\"{line}\""), "gets the short text alone"),
        (ENTRY.replace("\"back\"", "\"{command}\""), "gets the short text alone"),
        (ENTRY.replace("\"back\"", "\"--in={file}\""), "gets the short text alone"),
        (format!("{ENTRY}\nsame = \"json\""), "only JSON that comes back"),
        (format!("{ENTRY}\nsame = \"nearly\""), "compared as bytes or as json"),
        (format!("{session}call = [\"{{unit}}/tool\"]\nsame = \"bytes\""), "only JSON that comes back"),
    ] {
        let (manifest, script) = home.manifest(&Tool { name: "odd", script: "cat", entry: &entry }, "1.0");
        let said = home.refused(&["unit", "add", text(&manifest), "--from", text(&script)]);
        assert!(said.contains(why), "{entry}\n{said}");
    }
}

#[test]
fn our_own_words_are_short_and_off_until_a_person_wants_them() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("flavors/words");
    let Ok(files) = std::fs::read_dir(&folder) else { return };
    let mut names: Vec<String> = files
        .map(|file| file.unwrap().path())
        .filter(|place| place.extension().is_some_and(|end| end == "toml"))
        .map(|place| place.file_stem().unwrap().to_str().unwrap().into())
        .collect();
    names.sort();
    assert_eq!(names, ["less-code", "short-replies"]);
    let home = Home::new();
    let start = |session: &str| home.hook("start", &json!({"session_id": session}).to_string());
    for name in &names {
        let words = folder.join(format!("{name}.txt"));
        let said = std::fs::read_to_string(&words).unwrap();
        assert!(said.trim().len() <= 240, "{name}: {} letters", said.trim().len());
        home.say(&["unit", "add", text(&folder.join(format!("{name}.toml"))), "--from", text(&words)]);
        assert_eq!(start(&format!("{name}-added")), "", "{name} is off until it is switched on");
        home.say(&["switch", &format!("{name}.words"), "on"]);
        assert_eq!(start(&format!("{name}-on")), said);
        home.say(&["switch", &format!("{name}.words"), "off"]);
        assert_eq!(start(&format!("{name}-off")), "");
    }
    for name in &names {
        home.say(&["switch", &format!("{name}.words"), "on"]);
    }
    assert_eq!(start("both-on"), "", "two texts never speak in one session");
}

/// The folder `flavors/` is a package of its own. Without it everything here has to build and work as before.
#[test]
fn nothing_here_needs_the_folder_of_the_flavours() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |place: &Path| std::fs::read_to_string(place).unwrap();
    let mut files = vec![here.join("Cargo.toml"), here.join("build.sh"), here.join("install.sh")];
    for folder in ["src", "examples"] {
        files.extend(std::fs::read_dir(here.join(folder)).unwrap().map(|entry| entry.unwrap().path()));
    }
    for file in files.iter().filter(|place| place.is_file()) {
        assert!(!read(file).contains("flavors"), "{} names the folder", file.display());
    }
    let own = read(&files[0]);
    assert!(!own.contains("workspace") && !own.contains("path ="), "the two packages share nothing");
    let other = here.join("flavors/Cargo.toml");
    assert!(!other.exists() || !read(&other).contains(&format!("\n{NAME}")), "the flavours do not import {NAME}");
}

/// A new version needs no edit in a unit file: the short form stands for the address of the version that reads it.
/// A file for another processor is not asked for at all.
#[test]
fn our_own_files_come_from_this_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let home = Home::new();
    home.command("curl", "for word; do :; done; echo \"$word\" > \"$HOME/asked\"; exit 22");
    let own = concat!(env!("CARGO_PKG_REPOSITORY"), "/");
    let version = env!("CARGO_PKG_VERSION");
    let mut seen = 0;
    for folder in ["units", "flavors/words"] {
        let Ok(files) = std::fs::read_dir(root.join(folder)) else { continue };
        for file in files.map(|file| file.unwrap().path()).filter(|file| file.extension().is_some_and(|e| e == "toml"))
        {
            let words = std::fs::read_to_string(&file).unwrap();
            assert!(!words.contains(own), "{}: write {{release}} or {{source}} for our own address", file.display());
            let name = file.file_stem().unwrap().to_str().unwrap();
            let wanted = if words.contains("\"{release}/") {
                format!("{own}releases/download/v{version}/setsuzoku-{name}-linux-x86_64\n")
            } else if words.contains("\"{source}/") {
                format!("{own}raw/v{version}/{folder}/{name}.txt\n")
            } else {
                continue;
            };
            home.refused(&["unit", "add", text(&file)]);
            let asked = std::fs::read_to_string(home.path("home/asked")).ok();
            let runs_here = cfg!(target_arch = "x86_64") || !words.contains("processor = \"x86_64\"");
            assert_eq!(asked, runs_here.then_some(wanted), "{name}");
            let _ = std::fs::remove_file(home.path("home/asked"));
            seen += 1;
        }
    }
    assert!(seen > 0);
}
