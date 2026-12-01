use aoc;
use aoc::Day;
use getopts::Options;
use std::process;
use std::time::Duration;
use url::Url;

fn update_runtimes(day: i32, part1_duration: Duration, part2_duration: Duration) {
    let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let runtimes_path = workspace_root.join("runtimes.json");

    let mut runtimes: serde_json::Value = std::fs::read_to_string(&runtimes_path)
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    runtimes[format!("day{}", day)] = serde_json::json!({
        "part1Duration": part1_duration.as_secs_f64(),
        "part2Duration": part2_duration.as_secs_f64(),
    });

    let serialized = serde_json::to_string_pretty(&runtimes).unwrap();
    std::fs::write(&runtimes_path, serialized).unwrap();
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let program = args[0].clone();

    let mut opts = Options::new();
    opts.optflag("", "profile", "");
    opts.optflag("", "manifest-path", "");
    opts.optflag("h", "help", "print this help menu");
    opts.optopt("y", "year", "The year of the advent of code", "YEAR");
    opts.optopt("d", "day", "The day of the advent of code to run", "DAY");

    let matches = match opts.parse(&args[1..]) {
        Ok(m) => m,
        Err(f) => {
            println!("{}", f.to_string());
            process::exit(1);
        }
    };

    if matches.opt_present("h") {
        let brief = format!("Usage: {} [options]", program);
        print!("{}", opts.usage(&brief));
        process::exit(0);
    }

    let session_id = match aoc::session::get_session_id(&std::env::current_dir().unwrap()) {
        Some(id) => id,
        None => {
            println!("Session ID not found. Please create a .session file in the current directory with your session ID.");
            process::exit(2);
        }
    };

    let year = match matches.opt_get::<i32>("y") {
        Ok(Some(y)) => y,
        _ => {
            args[1].parse().unwrap()
        }
    };

    let day = match matches.opt_get::<i32>("d") {
        Ok(Some(d)) => d,
        _ => {
            args[2].parse().unwrap()
        }
    };


    let context = aoc::Context {
        url: Url::parse("https://adventofcode.com").unwrap(),
        data_dir: std::env::current_dir().unwrap().join("Data"),
        session_id,
    };
    let input = aoc::get_input(&year, &day, &context).await;
    match input {
        Ok(lines) => {

            let solver : Box<dyn Day> = match day {
                1 => Box::new(day1::Day1),
                // 2 => (day2::part1(&lines), day2::part2(&lines)),
                // 3 => (day3::part1(&lines), day3::part2(&lines)),
                // 4 => (day4::part1(&lines), day4::part2(&lines)),
                // 5 => (day5::part1(&lines), day5::part2(&lines)),
                // 6 => (day6::part1(&lines), day6::part2(&lines)),
                _ => {
                    println!("Day {} not implemented", day);
                    process::exit(3);
                }
            };

            let start_time = std::time::Instant::now();
            let part1 = solver.part1(&lines);
            let part1_duration = start_time.elapsed();
            println!("Part 1: {} - {:?}", part1, part1_duration);

            let start_time = std::time::Instant::now();
            let part2 = solver.part2(&lines);
            let part2_duration = start_time.elapsed();
            println!("Part 2: {} - {:?}", part2, part2_duration);

            update_runtimes(day, part1_duration, part2_duration);
        }
        Err(e) => println!("Error: {}", e),
    }
}
