//! Sentences that a person can add to one request. None is on by itself, and no table can bring or change one.

use crate::store::Store;
use crate::text::{Doing, NAME, Result, write_whole};
use serde_json::{Value, json};

/// The name of a sentence, its words as they were measured, and its price, which a person repeats to say yes.
const SENTENCES: [(&str, &str, &str); 1] =
    [("attacker", "Think like an attacker, and close every hole that you find.", "a typical job costs 73.5% more")];

fn known(name: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    SENTENCES.iter().find(|one| one.0 == name)
}

fn kept(store: &Store, name: &str) -> std::path::PathBuf {
    store.root.join("yes").join(name)
}

/// Whether a person said yes to this price of this sentence.
fn is_on(store: &Store, name: &str, price: &str) -> bool {
    std::fs::read_to_string(kept(store, name)).is_ok_and(|said| said == price)
}

/// Whether any sentence is on, so that the hooks of the setup are needed.
pub fn any_on(store: &Store) -> bool {
    SENTENCES.iter().any(|(name, _, price)| is_on(store, name, price))
}

/// Keeps the yes of a person. Nothing when the name is no sentence.
pub fn accept(store: &Store, name: &str, said: &str) -> Option<Result<String>> {
    let (name, words, price) = known(name)?;
    if said != *price {
        return Some(Err(format!(
            "these are not the words of its price. The whole line is:\n  {NAME} accept '{name}: {price}'"
        )));
    }
    let place = kept(store, name);
    let done = std::fs::create_dir_all(store.root.join("yes"))
        .doing("cannot keep your yes")
        .and_then(|()| write_whole(&place, price.as_bytes()));
    Some(done.map(|()| {
        format!("{name} is on: a request that ends with +{name} also tells Claude \"{words}\" In our test {price}.\n")
    }))
}

/// Takes the yes back. Nothing when the name is no sentence.
pub fn refuse(store: &Store, name: &str) -> Option<Result<String>> {
    let (name, ..) = known(name)?;
    let gone = std::fs::remove_file(kept(store, name)).map_err(|_| format!("you accepted no price of {name}"));
    Some(gone.map(|()| format!("{name} is off.\n")))
}

/// What Claude reads beside a request that ends with the mark of a sentence that is on. Otherwise nothing.
pub fn prompt(store: &Store, news: &Value) -> Option<Value> {
    if store.is_off() {
        return None;
    }
    let mark = news["prompt"].as_str()?.split_whitespace().next_back()?.strip_prefix('+')?;
    let (_, words, _) = known(mark).filter(|(name, _, price)| is_on(store, name, price))?;
    Some(json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": words}}))
}
