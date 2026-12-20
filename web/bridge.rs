// Browser transport for the same Session used by the CLI. The host supplies
// one local series. No prompts, credentials, or network services are needed.
mod metrics;
include!("engine.rs");
use std::cell::RefCell;
thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}
fn event(kind: &str, arg: &str, body: &str) {
    OUTPUT.with_borrow_mut(|out| out.push_str(&format!("{kind}\t{arg}\t{body}\n")));
}
fn request(kind: &str, arg: &str, log: &str) -> Result<String, String> {
    let action = match (kind, arg) {
        ("agent", _) => "6 price_history Use only the supplied series.",
        ("data", "price_history LOCAL") => {
            return INPUT.with_borrow(|buf| {
                String::from_utf8(buf.clone()).map_err(|_| "Invalid data".into())
            });
        }
        ("model", "lead") if log.contains("Action: DELEGATE risk") => {
            "FINAL Research complete [1] [2]"
        }
        ("model", "lead") if log.contains("Action: DELEGATE quant") => {
            "DELEGATE risk Assess drawdown from [1]"
        }
        ("model", "lead") => "DELEGATE quant Read the closing prices",
        ("model", "quant") if log.contains("Action: DATA") => "FINAL Closing prices [1]",
        ("model", "quant") => "DATA price_history LOCAL",
        ("model", "risk") if log.contains("Action: RISK") => "FINAL Risk report [2]",
        ("model", "risk") => "RISK 1",
        _ => return Err("Unknown request".into()),
    };
    Ok(action.into())
}

// JavaScript writes exactly len bytes before run and copies the result before
// the next invocation. Buffers are retained by the module between calls.
#[unsafe(no_mangle)]
pub extern "C" fn prepare(len: usize) -> *mut u8 {
    if len > 100_000 {
        return std::ptr::null_mut();
    }
    INPUT.with_borrow_mut(|buf| {
        buf.resize(len, 0);
        buf.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn run() -> *const u8 {
    OUTPUT.with_borrow_mut(|out| out.clear());
    let mut session = Session {
        catalog: String::new(),
        agents: vec!["quant".into(), "risk".into()],
        sources: vec![],
        remaining: 10,
    };
    match session.research("lead", "Analyze the local series") {
        Ok(_) if session.sources.len() == 2 => event("report", "risk", &session.sources[1].body),
        _ => event("error", "risk", "Check the supplied prices."),
    }
    OUTPUT.with_borrow(|out| out.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn size() -> usize {
    OUTPUT.with_borrow(|out| out.len())
}
