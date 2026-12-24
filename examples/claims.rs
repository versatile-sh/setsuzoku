//! Shows with numbers why a choice needs new jobs. Usage: `claims RESULTS_FOLDER`.

use serde_json::Value;

struct Dice(u64);

impl Dice {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn bell(&mut self) -> f64 {
        (-2.0 * (1.0 - self.next()).ln()).sqrt() * (std::f64::consts::TAU * self.next()).cos()
    }
}

fn mean(all: &[f64]) -> f64 {
    all.iter().sum::<f64>() / all.len() as f64
}

fn percent(log: f64) -> f64 {
    (log.exp() - 1.0) * 100.0
}

fn useless_tools(dice: &mut Dice) {
    println!("Tools that do nothing, 9 libraries each, costs that differ by about 25% from one library to the next");
    println!("tools\tbest one seems to change cost by\tsame tool on 9 new libraries\ta tool passes a 5% test by luck");
    let limit = 2.306;
    for tools in [1, 3, 8, 23] {
        let (mut seen, mut again, mut lucky) = (Vec::new(), Vec::new(), 0);
        let rounds = 20_000;
        for _ in 0..rounds {
            let mut best = f64::MAX;
            let mut passed = false;
            for _ in 0..tools {
                let costs: Vec<f64> = (0..9).map(|_| 0.25 * dice.bell()).collect();
                let middle = mean(&costs);
                let spread = (costs.iter().map(|c| (c - middle).powi(2)).sum::<f64>() / 8.0).sqrt();
                passed |= (middle / (spread / 3.0)).abs() > limit;
                best = best.min(middle);
            }
            seen.push(best);
            again.push(mean(&(0..9).map(|_| 0.25 * dice.bell()).collect::<Vec<_>>()));
            lucky += u32::from(passed);
        }
        let share = 100.0 * f64::from(lucky) / f64::from(rounds);
        println!("{tools}\t{:+.1}%\t{:+.1}%\t{share:.0}%", percent(mean(&seen)), percent(mean(&again)));
    }
}

fn halves(dice: &mut Dice, result: &Value) -> Option<(f64, f64, f64)> {
    let names: Vec<&str> = result["arms"].as_array()?.iter().filter_map(|a| a["name"].as_str()).collect();
    let mut families: std::collections::BTreeMap<&str, Vec<Vec<f64>>> = Default::default();
    for item in result["items"].as_array()? {
        let tokens = &item["metrics"]["tokens"];
        let base = tokens[names[0]].as_f64()?;
        let row = names
            .iter()
            .map(|n| tokens[*n].as_f64().map(|t| (t.max(1.0) / base.max(1.0)).ln()))
            .collect::<Option<_>>()?;
        families.entry(item["family"].as_str()?).or_default().push(row);
    }
    let rows: Vec<Vec<f64>> = families
        .values()
        .map(|f| (0..names.len()).map(|a| mean(&f.iter().map(|r| r[a]).collect::<Vec<_>>())).collect())
        .collect();
    if rows.len() < 6 || names.len() < 3 {
        return None;
    }
    let (mut chosen, mut fresh, mut other) = (Vec::new(), Vec::new(), 0);
    let rounds = 4000;
    for _ in 0..rounds {
        let mut order: Vec<usize> = (0..rows.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, (dice.next() * (i + 1) as f64) as usize);
        }
        let (a, b) = order.split_at(rows.len() / 2);
        let gain = |half: &[usize], arm: usize| mean(&half.iter().map(|i| rows[*i][arm]).collect::<Vec<_>>());
        let best =
            |half: &[usize]| (0..names.len()).min_by(|x, y| gain(half, *x).total_cmp(&gain(half, *y))).unwrap_or(0);
        chosen.push(gain(a, best(a)));
        fresh.push(gain(b, best(a)));
        other += u32::from(best(a) != best(b));
    }
    Some((percent(mean(&chosen)), percent(mean(&fresh)), 100.0 * f64::from(other) / f64::from(rounds)))
}

fn main() {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    useless_tools(&mut dice);
    println!(
        "\nOur published results, cut into two halves 4,000 times: choose the smallest output in one half, look at it in the other"
    );
    println!("test\ttokens in the half that chose\ttokens in the other half\tthe other half chooses another side");
    let folder = std::env::args().nth(1).expect("the folder with the results of ai-tool-bench");
    let mut files: Vec<_> =
        std::fs::read_dir(folder).unwrap().flatten().map(|f| f.path()).filter(|p| p.is_file()).collect();
    files.sort();
    for file in files {
        let result: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap_or_default();
        if let Some((chosen, fresh, other)) = halves(&mut dice, &result) {
            println!("{}\t{chosen:+.1}%\t{fresh:+.1}%\t{other:.0}%", result["id"].as_str().unwrap_or("?"));
        }
    }
}
