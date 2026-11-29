use std::collections::HashMap;

fn main() {
    let input = include_str!("../input.txt");
    //let input = include_str!("../input_sample.txt");

    let (initial, rules) = input.split_once("\n\n").unwrap();
    let rules: HashMap<(char, char), char> = rules
        .lines()
        .map(|l| {
            let (a, ch_between) = l.split_once(" -> ").unwrap();
            let cs: Vec<char> = a.chars().collect();
            let [ch1, ch2] = cs[..] else { panic!(); };
            ((ch1, ch2), ch_between.chars().next().unwrap())
        }).collect();

    let mut cache: HashMap<(char, char, usize), HashMap<char, u64>> = HashMap::new();
    //for i in 0..=40 {
    //    let step0 = calculate_counts(initial, i, &rules, &mut cache);
    //    println!("Debug {i}: {step0}");
    //}

    let step1 = calculate_counts(initial, 10, &rules, &mut cache);
    println!("Part 1: {}", step1);
    let step2 = calculate_counts(initial, 40, &rules, &mut cache);
    println!("Part 2: {}", step2);
}

fn calculate_counts(initial: &str,
                    steps: usize,
                    rules: &HashMap<(char, char), char>,
                    cache: &mut HashMap<(char, char, usize), HashMap<char, u64>>
) -> u64 {
    let mut counts: HashMap<char, u64> = HashMap::new();

    for (ch1, ch2) in initial.chars().zip(initial.chars().skip(1)) {
        let counts1 = count_chars(ch1, ch2, steps, &rules, cache);

        for (k, value) in counts1.iter() {
            if let Some(v) = counts.get_mut(k) {
                *v += value;
            } else {
                counts.insert(*k, *value);
            }
        }
    }
    let last_char = initial.chars().last().unwrap();
    if let Some(v) = counts.get_mut(&last_char) {
        *v += 1;
    } else {
        counts.insert(last_char, 1);
    }

    let max = counts.iter().map(|(_k, v)| v).max().unwrap();
    let min = counts.iter().map(|(_k, v)| v).min().unwrap();

    return (max - min) as u64;
}

fn count_chars(ch1: char,
               ch2: char,
               steps: usize,
               rules: &HashMap<(char, char), char>,
               cache: &mut HashMap<(char, char, usize), HashMap<char, u64>>)
    -> HashMap<char, u64> {
    if let Some(res) = cache.get(&(ch1, ch2, steps)) {
        return res.clone();
    }

    let mut counts: HashMap<char, u64> = HashMap::new();
    if steps == 0 {
        if let Some(v) = counts.get_mut(&ch1) {
            *v += 1;
        } else {
            counts.insert(ch1, 1);
        }
        return counts;
    }

    if let Some(ch_between) = rules.get(&(ch1, ch2)) {
        let counts1 = count_chars(ch1, *ch_between, steps - 1, rules, cache);
        let counts2 = count_chars(*ch_between, ch2, steps - 1, rules, cache);

        for (k, value) in counts1.iter().chain(counts2.iter()) {
            if let Some(v) = counts.get_mut(k) {
                *v += value;
            } else {
                counts.insert(*k, *value);
            }
        }
    }

    cache.insert((ch1, ch2, steps), counts.clone());

    counts
}
