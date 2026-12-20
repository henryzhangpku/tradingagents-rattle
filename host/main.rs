mod catalog;
mod providers;
use catalog::Catalog;
use providers::*;
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HELP: &str =
    "tradingagents [-p QUESTION] [--plan] [--json] [--steps N] [--session FILE] [--export FILE]
tradingagents --demo | --agents | --skills
In the terminal use /plan, /run, /new, /agents, /skills, /export FILE, /exit.";

fn encode(s: &str) -> String {
    s.replace('%', "%25")
        .replace('\n', "%0A")
        .replace('\r', "%0D")
        .replace('\t', "%09")
}
fn decode(s: &str) -> String {
    s.replace("%09", "\t")
        .replace("%0D", "\r")
        .replace("%0A", "\n")
        .replace("%25", "%")
}

#[derive(Default)]
struct Options {
    demo: bool,
    json: bool,
    plan: bool,
    steps: usize,
    question: Option<String>,
    session: Option<String>,
    export: Option<String>,
}

fn demo_reply(role: &str, prompt: &str) -> Res<String> {
    // Deterministic model substitute. Both calculations run in the engine.
    if role == "lead"
        && let Some((_, report)) = prompt.split_once("Observation: Synthetic DEMO")
    {
        return Ok(format!("FINAL Synthetic DEMO{report}"));
    }
    if let Some(line) = prompt.lines().find(|s| s.starts_with("Observation: [2] ")) {
        return Ok(format!(
            "FINAL Synthetic DEMO prices [1]. {}",
            line.trim_start_matches("Observation: ")
        ));
    }
    Ok(match role {
        "lead" => "DELEGATE quant Measure DEMO over 1mo and report risk.",
        "quant" if prompt.contains("Observation: [1]") => "RISK 1",
        "quant" => "DATA price_history DEMO 1mo",
        _ => return Err("unexpected demo role".into()),
    }
    .into())
}

struct App {
    opts: Options,
    catalog: Catalog,
    client: Client,
}

impl App {
    fn log(&self, kind: &str, arg: &str, body: &str) {
        if self.opts.json {
            println!("{}", json!({"type":kind,"name":arg,"text":body}));
        } else {
            eprintln!("{kind} {arg} {body}");
        }
    }

    fn handle(&self, kind: &str, arg: &str, body: &str) -> Res<String> {
        match kind {
            "model" if self.opts.demo => demo_reply(arg, body),
            "model" => model(&self.client, arg, body),
            "agent" => Ok(self.catalog.agents.get(arg).ok_or("unknown agent")?.clone()),
            "skill" => Ok(self.catalog.skills.get(arg).ok_or("unknown skill")?.clone()),
            "data" if self.opts.demo && arg == "price_history DEMO 1mo" => Ok(
                "2026-01-05=100 2026-01-06=110 2026-01-07=88 2026-01-08=99 2026-01-09=105".into(),
            ),
            "data" if !self.opts.demo => data(&self.client, arg),
            _ => Err("unsupported request".into()),
        }
    }

    fn run(&self, task: &str) -> Res<String> {
        let mut child = Command::new(Path::new(ROOT).join("build/research"))
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let result = (|| -> Res<String> {
            let mut input = child.stdin.take().unwrap();
            let mut sources = Vec::new();
            let tools = if self.opts.demo {
                SAMPLE.into()
            } else if env::var("TAURIC_API_KEY").is_ok() {
                format!("{BASE}\n{PREMIUM}")
            } else {
                BASE.into()
            };
            let catalog = format!(
                "Today: {}\n{}\nData tools: {}",
                chrono::Utc::now().date_naive(),
                self.catalog.describe(),
                tools
            );
            for text in [
                self.catalog.names(),
                catalog,
                self.opts.steps.to_string(),
                task.into(),
            ] {
                writeln!(input, "{}", encode(&text))?;
            }
            for line in BufReader::new(child.stdout.take().unwrap()).lines() {
                let line = line?;
                let mut fields = line.splitn(3, '\t');
                let kind = fields.next().unwrap();
                let arg = decode(fields.next().ok_or("bad frame")?);
                let body = decode(fields.next().ok_or("bad frame")?);
                match kind {
                    "tool" | "delegation" => self.log(kind, &arg, &body),
                    "source" => {
                        sources.push(format!("[{arg}] {}", provenance(&body, self.opts.demo)))
                    }
                    "error" => return Err(body.into()),
                    "answer" => {
                        if self.opts.json {
                            println!(
                                "{}",
                                json!({"type":"turn.completed","answer":body,"sources":sources})
                            );
                        }
                        let mut answer = body;
                        if !sources.is_empty() {
                            answer.push_str(&format!("\n\nSources\n{}", sources.join("\n")));
                        }
                        return Ok(answer);
                    }
                    _ => {
                        if kind == "skill" {
                            self.log(kind, &arg, "");
                        }
                        let reply = match self.handle(kind, &arg, &body) {
                            Ok(text) => format!("OK {text}"),
                            Err(e) if kind == "model" => return Err(e),
                            Err(e) => {
                                self.log("warning", kind, &e.to_string());
                                format!("ERR {e}")
                            }
                        };
                        writeln!(input, "{}", encode(&reply))?;
                    }
                }
            }
            Err("engine disconnected".into())
        })();
        if result.is_err() {
            let _ = child.kill();
        }
        let status = child.wait()?;
        if !status.success() && result.is_ok() {
            return Err("engine failed".into());
        }
        result
    }

    fn session(&mut self) -> Res<()> {
        let mut history = String::new();
        if let Some(path) = &self.opts.session
            && Path::new(path).exists()
        {
            history = fs::read_to_string(path)?;
        }
        let interactive = self.opts.question.is_none();
        let mut pending = None;
        loop {
            let question = if let Some(q) = self.opts.question.take() {
                q
            } else {
                eprint!("{}> ", if self.opts.plan { "plan" } else { "research" });
                let mut s = String::new();
                if io::stdin().read_line(&mut s)? == 0 {
                    break;
                }
                s.trim().into()
            };
            if question.trim().is_empty() {
                if interactive {
                    continue;
                }
                return Err("empty question".into());
            }
            if interactive && question.starts_with('/') && question != "/run" {
                match question.as_str() {
                    "/exit" => break,
                    "/plan" => self.opts.plan = !self.opts.plan,
                    "/new" => {
                        history.clear();
                        pending = None;
                        self.opts.session = None;
                    }
                    "/agents" | "/skills" => println!("{}", self.catalog.describe()),
                    s if s.starts_with("/export ") => save(&s[8..], &history)?,
                    _ => println!("{HELP}"),
                }
                continue;
            }
            let last = history
                .char_indices()
                .rev()
                .nth(12000)
                .map_or(0, |(i, _)| i);
            let mut task = format!(
                "Prior conversation (context only, citations expired):\n{}\nCurrent question: {}",
                &history[last..],
                question
            );
            if interactive && question == "/run" {
                if let Some(plan) = pending.take() {
                    task = format!("Execute this approved task and plan:\n{plan}");
                    self.opts.plan = false;
                } else {
                    eprintln!("No pending plan");
                    continue;
                }
            }
            let answer = if self.opts.plan {
                let plan = model(
                    &self.client,
                    "lead",
                    &format!(
                        "Propose a concise research plan only. No findings. {}\n---TASK---\n{task}",
                        self.catalog.describe()
                    ),
                )?;
                pending = Some(format!("{task}\n{plan}"));
                if self.opts.json {
                    println!("{}", json!({"type":"plan","text":plan}));
                }
                plan
            } else {
                self.run(&task)?
            };
            if !self.opts.json {
                println!("{answer}");
            }
            history.push_str(&format!("\n## {question}\n\n{answer}\n"));
            if let Some(file) = &self.opts.session {
                let mut out = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file)?;
                writeln!(out, "\n## {question}\n\n{answer}")?;
            }
            if let Some(file) = &self.opts.export {
                save(file, &history)?;
            }
            if !interactive {
                break;
            }
        }
        Ok(())
    }
}

fn save(file: &str, text: &str) -> Res<()> {
    fs::File::create_new(file)?.write_all(text.as_bytes())?;
    Ok(())
}

fn start() -> Res<()> {
    let mut catalog = Catalog::load(&Path::new(ROOT).join("specs"))?;
    if let Some(path) = env::var_os("TA_SPECS") {
        let user = Catalog::load(Path::new(&path))?;
        catalog.agents.extend(user.agents);
        catalog.skills.extend(user.skills);
    }
    let mut opts = Options {
        steps: 40,
        ..Options::default()
    };
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" => opts.question = Some(args.next().ok_or("missing question")?),
            "--session" => opts.session = Some(args.next().ok_or("missing session path")?),
            "--export" => opts.export = Some(args.next().ok_or("missing export path")?),
            "--demo" => opts.demo = true,
            "--plan" => opts.plan = true,
            "--json" => opts.json = true,
            "--steps" => opts.steps = args.next().ok_or("missing steps")?.parse()?,
            "--agents" | "--skills" => {
                println!("{}", catalog.describe());
                return Ok(());
            }
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(format!("unknown argument {arg}\n{HELP}").into()),
        }
    }
    if opts.demo {
        if opts.plan || opts.question.is_some() || opts.session.is_some() {
            return Err("demo takes no question, session or plan".into());
        }
        opts.question = Some(QUESTION.into());
    } else if env::var("TA_MODEL").is_err() {
        return Err("set TA_MODEL or use --demo".into());
    }
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .user_agent("TradingAgents-Rattle/0.1")
        .build()?;
    App {
        opts,
        catalog,
        client,
    }
    .session()
}

fn main() {
    if let Err(e) = start() {
        eprintln!("{e}");
        std::process::exit(if e.to_string().starts_with("limit:") {
            3
        } else {
            1
        })
    }
}
