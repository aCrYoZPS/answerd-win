use crate::{compress, solver::Solver};
use chrono::Local;
use image::RgbaImage;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::PathBuf,
    time::Instant,
};

struct Opts {
    dir: PathBuf,
    answers: PathBuf,
    sizes: Vec<u32>,
    qualities: Vec<u8>,
    reps: u32,
}

struct Shot {
    id: String,
    expected: String,
    img: RgbaImage,
}

#[derive(Default)]
struct Stats {
    n: u32,
    correct: u32,
    errors: u32,
    ms: Vec<u128>,
    tokens: Vec<u32>,
    bytes: Vec<usize>,
}

fn parse_list<T: std::str::FromStr>(s: &str) -> Result<Vec<T>, String> {
    s.split(',')
        .map(|v| v.trim().parse().map_err(|_| format!("bad list value: {v}")))
        .collect()
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut it = args.iter();
    let dir = PathBuf::from(it.next().ok_or("usage: bench <shots_dir> [--answers FILE] [--sizes 768,1024] [--qualities 60,85] [--reps N]")?);
    let answers = dir.parent().unwrap_or(&dir).join("answers.txt");
    let mut opts = Opts {
        dir,
        answers,
        sizes: vec![768, 1024, 1280, 1568, 1920],
        qualities: vec![60, 85],
        reps: 1,
    };
    while let Some(flag) = it.next() {
        let val = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--answers" => opts.answers = PathBuf::from(val),
            "--sizes" => opts.sizes = parse_list(val)?,
            "--qualities" => opts.qualities = parse_list(val)?,
            "--reps" => opts.reps = val.parse().map_err(|_| "bad --reps")?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    Ok(opts)
}

fn digits(s: &str) -> String {
    let mut d: Vec<char> = s.chars().filter(char::is_ascii_digit).collect();
    d.sort();
    d.dedup();
    d.into_iter().collect()
}

fn csv_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\"").replace(['\r', '\n'], " "))
}

fn load(opts: &Opts) -> Result<Vec<Shot>, String> {
    let key = fs::read_to_string(&opts.answers)
        .map_err(|e| format!("can't read {}: {e}", opts.answers.display()))?;
    let mut shots = Vec::new();
    for line in key.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (id, ans) = line
            .split_once(char::is_whitespace)
            .ok_or(format!("bad answer line: {line}"))?;
        let path = opts.dir.join(format!("{id}.png"));
        if !path.exists() {
            println!("skip {id}: {} not found", path.display());
            continue;
        }
        let img = image::open(&path)
            .map_err(|e| format!("can't decode {}: {e}", path.display()))?
            .to_rgba8();
        shots.push(Shot {
            id: id.to_owned(),
            expected: digits(ans),
            img,
        });
    }
    if shots.is_empty() {
        return Err(format!("no screenshots found in {}", opts.dir.display()));
    }
    Ok(shots)
}

fn mean<T: Copy + Into<f64>>(v: &[T]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.iter().map(|&x| x.into()).sum::<f64>() / v.len() as f64
}

pub fn run(solver: &Solver, args: &[String]) -> Result<(), String> {
    let opts = parse(args)?;
    let shots = load(&opts)?;
    let total = shots.len() * opts.sizes.len() * opts.qualities.len() * opts.reps as usize;
    println!(
        "{} screenshots, sizes {:?}, qualities {:?}, reps {} -> {total} requests",
        shots.len(),
        opts.sizes,
        opts.qualities,
        opts.reps
    );

    let _ = solver.ask_text("1+1? 1) 2 2) 3".to_owned());

    let csv_path = opts.dir.join(format!(
        "results-{}.csv",
        Local::now().format("%Y%m%d-%H%M%S")
    ));
    let mut csv = File::create(&csv_path).map_err(|e| format!("can't create csv: {e}"))?;
    writeln!(csv, "rep,file,max_side,quality,width,height,bytes,encode_ms,request_ms,prompt_tokens,finish_reason,expected,answer,correct")
        .map_err(|e| e.to_string())?;

    let mut stats: BTreeMap<(u32, u8), Stats> = BTreeMap::new();
    let mut done = 0;

    for rep in 1..=opts.reps {
        for shot in &shots {
            let (w, h) = shot.img.dimensions();
            for &size in &opts.sizes {
                for &quality in &opts.qualities {
                    done += 1;
                    let (ow, oh) = if w.max(h) > size {
                        let k = size as f32 / w.max(h) as f32;
                        ((w as f32 * k) as u32, (h as f32 * k) as u32)
                    } else {
                        (w, h)
                    };

                    let t = Instant::now();
                    let url = compress(shot.img.as_raw().clone(), w, h, size, quality)
                        .ok_or("jpeg encoding failed")?;
                    let encode_ms = t.elapsed().as_millis();
                    let bytes = url.len();

                    let t = Instant::now();
                    let res = solver.ask_img_reply(url);
                    let request_ms = t.elapsed().as_millis();

                    let s = stats.entry((size, quality)).or_default();
                    s.n += 1;
                    let (answer, tokens, finish, correct) = match res {
                        Ok(r) => {
                            let ok = digits(&r.content) == shot.expected;
                            s.ms.push(request_ms);
                            s.bytes.push(bytes);
                            if let Some(t) = r.prompt_tokens {
                                s.tokens.push(t);
                            }
                            (r.content, r.prompt_tokens, r.finish_reason, ok)
                        }
                        Err(e) => {
                            s.errors += 1;
                            (format!("ERROR: {e}"), None, None, false)
                        }
                    };
                    if correct {
                        s.correct += 1;
                    }

                    println!(
                        "[{done}/{total}] {} {size}/{quality}: {request_ms} ms, tokens {}, expected {} got {:?} {}",
                        shot.id,
                        tokens.map_or("-".to_owned(), |t| t.to_string()),
                        shot.expected,
                        answer,
                        if correct { "OK" } else { "WRONG" }
                    );
                    writeln!(
                        csv,
                        "{rep},{},{size},{quality},{ow},{oh},{bytes},{encode_ms},{request_ms},{},{},{},{},{correct}",
                        shot.id,
                        tokens.map_or(String::new(), |t| t.to_string()),
                        finish.unwrap_or_default(),
                        shot.expected,
                        csv_field(&answer),
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
        }
    }

    println!("\nmax_side quality  accuracy  errors  mean_ms  median_ms  mean_tokens  mean_kb");
    for ((size, quality), s) in &stats {
        let mut ms = s.ms.clone();
        ms.sort();
        let median = ms.get(ms.len() / 2).copied().unwrap_or(0);
        println!(
            "{size:>8} {quality:>7}  {:>3}/{:<3}   {:>6}  {:>7.0}  {:>9}  {:>11.0}  {:>7.1}",
            s.correct,
            s.n,
            s.errors,
            mean(&ms.iter().map(|&x| x as f64).collect::<Vec<_>>()),
            median,
            mean(&s.tokens),
            mean(&s.bytes.iter().map(|&x| x as f64).collect::<Vec<_>>()) / 1024.0,
        );
    }
    println!("\nper-request results: {}", csv_path.display());
    Ok(())
}
