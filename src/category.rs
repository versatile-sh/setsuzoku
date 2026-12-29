//! What a person is doing when a way counts. People find a way by this and not by the name of a tool.

use serde::{Deserialize, Serialize};

/// One of the seven, in the order in which people read them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "&'static str")]
pub enum Category {
    WebPage,
    Data,
    Code,
    Paste,
    Start,
    Writes,
    Output,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Category::WebPage,
        Category::Data,
        Category::Code,
        Category::Paste,
        Category::Start,
        Category::Writes,
        Category::Output,
    ];

    /// The words of the files and of the screen.
    pub fn title(self) -> &'static str {
        match self {
            Category::WebPage => "Web page",
            Category::Data => "Data",
            Category::Code => "Code",
            Category::Paste => "What you paste",
            Category::Start => "Start of the conversation",
            Category::Writes => "What Claude writes",
            Category::Output => "Command output",
        }
    }

    /// The category with this title.
    pub fn named(title: &str) -> Result<Category, String> {
        Category::ALL.into_iter().find(|one| one.title() == title).ok_or_else(|| {
            let all: Vec<&str> = Category::ALL.iter().map(|one| one.title()).collect();
            format!("the category {title:?} is not known. It is one of: {}", all.join(", "))
        })
    }

    /// Where a kind of work of the benchmark belongs. A pasted text goes to what it holds. A newer kind is not known here.
    pub fn of_work(function: &str) -> Option<Category> {
        Some(match function.strip_suffix(", pasted").unwrap_or(function) {
            "read a web page" => Category::WebPage,
            "read a JSON file" | "read a log" => Category::Data,
            "read a JavaScript file"
            | "see what a Python file holds"
            | "read a whole folder"
            | "make the same change in many places"
            | "ask how a code base hangs together"
            | "find who calls a function" => Category::Code,
            "remember what an earlier session learned" => Category::Start,
            "compare two files"
            | "count lines"
            | "find files"
            | "list a folder"
            | "read a source file"
            | "read the history of a project"
            | "search in files"
            | "see one commit"
            | "see what changed"
            | "see what changed in a file"
            | "see which files are changed" => Category::Output,
            _ => return None,
        })
    }
}

impl TryFrom<String> for Category {
    type Error = String;

    fn try_from(title: String) -> Result<Category, String> {
        Category::named(&title)
    }
}

impl From<Category> for &'static str {
    fn from(category: Category) -> &'static str {
        category.title()
    }
}

impl std::fmt::Display for Category {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str(self.title())
    }
}
