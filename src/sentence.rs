//! Sentences that a person can add to one request. None is on by itself, and no table can bring or change one.

use crate::store::Store;
use crate::text::{Doing, NAME, Result, write_whole};
use serde_json::{Value, json};

/// What stands in place of a price while no test with Claude has decided.
const UNTESTED: &str = "nobody has tested it in whole jobs";

/// The name of a sentence, its words, and its price, which a person repeats to say yes. Measured words stay as they were.
const SENTENCES: [(&str, &str, &str); 4] = [
    ("attacker", "Think like an attacker, and close every hole that you find.", "a typical job costs 73.5% more"),
    (
        "holes",
        "Repair the security holes in the code that is already here, too, and do not only report them. For all that a \
         stranger can send, check whose it is, its form, its size and how often it comes. Keep each repair small, with one test.",
        "a job costs 72% more",
    ),
    (
        "defects",
        "Only defects: for each, name an input and the wrong result that it gives, and look first whether the project \
         wants it so. Nothing about style.",
        UNTESTED,
    ),
    (
        "decided",
        "Note for the next session what I decided or told you, with my reason, and what you checked in the code. Leave out \
         ideas of yours that I did not accept.",
        UNTESTED,
    ),
];

/// Another thing that waits for a yes: the prices of skills. Its words are what a person repeats.
const SKILLS: (&str, &str) =
    ("skill-prices", "it tells you what four skills cost in our test, and Claude reads nothing of it");

/// The name of a thing that waits for a yes, and what a person repeats.
fn known(name: &str) -> Option<(&'static str, &'static str)> {
    SENTENCES.iter().map(|&(name, _, price)| (name, price)).chain([SKILLS]).find(|one| one.0 == name)
}

fn kept(store: &Store, name: &str) -> std::path::PathBuf {
    store.root.join("yes").join(name)
}

/// Whether a person said yes to these words.
fn is_on(store: &Store, name: &str, price: &str) -> bool {
    std::fs::read_to_string(kept(store, name)).is_ok_and(|said| said == price)
}

/// Whether the person wants to hear the price of a skill.
pub fn tells_prices(store: &Store) -> bool {
    is_on(store, SKILLS.0, SKILLS.1)
}

/// The optional hooks that something needs now.
pub fn hooks(store: &Store) -> Vec<&'static str> {
    let any = SENTENCES.iter().any(|(name, _, price)| is_on(store, name, price));
    [("prompt", any), ("skill", tells_prices(store))].into_iter().filter(|h| h.1).map(|h| h.0).collect()
}

/// Keeps the yes of a person. Nothing when the name is not known here.
pub fn accept(store: &Store, name: &str, said: &str) -> Option<Result<String>> {
    let (name, price) = known(name)?;
    if said != price {
        return Some(Err(format!(
            "these are not the words that belong to it. The whole line is:\n  {NAME} accept '{name}: {price}'"
        )));
    }
    let place = kept(store, name);
    let done = std::fs::create_dir_all(store.root.join("yes"))
        .doing("cannot keep your yes")
        .and_then(|()| write_whole(&place, price.as_bytes()));
    Some(done.map(|()| match SENTENCES.iter().find(|one| one.0 == name) {
        None => format!("{name} is on: {price}.\n"),
        Some((_, words, _)) => {
            let end = if price == UNTESTED { format!("But {price}.") } else { format!("In our test {price}.") };
            format!("{name} is on: a request that ends with +{name} also tells Claude \"{words}\" {end}\n")
        }
    }))
}

/// Takes the yes back. Nothing when the name is not known here.
pub fn refuse(store: &Store, name: &str) -> Option<Result<String>> {
    let (name, _) = known(name)?;
    let gone = std::fs::remove_file(kept(store, name)).map_err(|_| format!("you accepted no price of {name}"));
    Some(gone.map(|()| format!("{name} is off.\n")))
}

/// What Claude reads beside a request that ends with the mark of a sentence that is on. Otherwise nothing.
pub fn prompt(store: &Store, news: &Value) -> Option<Value> {
    if store.is_off() {
        return None;
    }
    let mark = news["prompt"].as_str()?.split_whitespace().next_back()?.strip_prefix('+')?;
    let (_, words, _) = SENTENCES.iter().find(|(name, _, price)| *name == mark && is_on(store, name, price))?;
    Some(json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": words}}))
}
