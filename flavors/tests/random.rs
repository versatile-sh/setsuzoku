mod common;

use common::run;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.roll(from.len())]
    }
}

const VALUES: [&str; 14] =
    ["1", "1.0", "-2e+9", "true", "null", "\"\"", "\"a\"", "\"1\"", "\"a,b\"", "\"\\u0041\"", "\"[\"", "{}", "[]", "0"];

fn json(dice: &mut Dice, depth: usize) -> String {
    let count = dice.roll(4);
    match dice.roll(if depth > 3 { 1 } else { 4 }) {
        1 => {
            let items: Vec<String> = (0..count).map(|_| json(dice, depth + 1)).collect();
            format!("[{}]", items.join(","))
        }
        2 => {
            let pairs: Vec<String> = (0..count)
                .map(|_| format!("{}:{}", dice.pick(&["\"a\"", "\"b\"", "\"c d\"", "\"\""]), json(dice, depth + 1)))
                .collect();
            format!("{{{}}}", pairs.join(","))
        }
        3 => {
            let keys = ["\"id\"", "\"a long name\"", "\"kind\""];
            let rows: Vec<String> = (0..count + 1)
                .map(|_| {
                    let mut pairs = Vec::new();
                    for key in keys {
                        if dice.roll(6) > 0 {
                            pairs.push(format!("{key}:{}", json(dice, depth + 2)));
                        }
                    }
                    format!("{{{}}}", pairs.join(","))
                })
                .collect();
            format!("[{}]", rows.join(","))
        }
        _ => dice.pick(&VALUES).to_string(),
    }
}

/// Whatever goes in, the program ends well, and either its own check passed or the input comes out as it was.
fn holds(args: &[&str], input: &[u8]) -> bool {
    let done = run(args, input);
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && !said.contains("internal"), "{said}: {:?}", String::from_utf8_lossy(input));
    assert!(said.is_empty() || done.stdout == input, "{:?}", String::from_utf8_lossy(input));
    said.is_empty()
}

#[test]
fn random_json_comes_back() {
    let mut dice = Dice(0x70_50);
    for _ in 0..600 {
        let text = json(&mut dice, 0);
        assert!(holds(&["json"], text.as_bytes()), "{text}");
        let short = run(&["json"], text.as_bytes()).stdout;
        assert_eq!(run(&["json", "--back"], &short).stdout, text.as_bytes(), "{}", String::from_utf8_lossy(&short));
        let mut broken = text.into_bytes();
        let at = dice.roll(broken.len());
        broken[at] = dice.roll(128) as u8;
        holds(&["json"], &broken);
        holds(&["json", "--back"], &broken);
    }
}
