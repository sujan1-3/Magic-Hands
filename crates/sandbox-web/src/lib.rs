//! Fixed bounded request buffer. The guest owns all memory and imports no functions.
//! JS writes UTF-8 between calls, then copies the response before the next call.
use magichands_core::{Command, Session, provider};
use serde_json::{Value, json};
use std::cell::RefCell;
const MAX: usize = 65536;
struct Bridge {
    input: Box<[u8; MAX]>,
    output: Vec<u8>,
    engine: Session,
}
thread_local! {
 static BRIDGE:RefCell<Bridge>=RefCell::new(Bridge{
  input:Box::new([0;MAX]),output:Vec::new(),engine:Session::default()
 });
}
#[unsafe(no_mangle)]
pub extern "C" fn input_ptr() -> *mut u8 {
    BRIDGE.with_borrow_mut(|b| b.input.as_mut_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    BRIDGE.with_borrow(|b| b.output.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn run(len: usize) -> usize {
    BRIDGE.with_borrow_mut(|b| {
        let request = b
            .input
            .get(..len)
            .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok());
        b.output = match request {
            Some(v) if v["op"] == "catalog" => serde_json::to_vec(provider::TASKS),
            Some(v) if v["op"] == "suggest" => serde_json::to_vec(
                &json!({"id":provider::suggest(v["text"].as_str().unwrap_or(""))}),
            ),
            Some(v) if v["op"] == "voice" => serde_json::to_vec(&magichands_core::voice::decide(
                v["text"].as_str().unwrap_or(""),
                v["point"].as_str().unwrap_or(""),
                v["confidence"]
                    .as_u64()
                    .and_then(|v| u8::try_from(v).ok())
                    .unwrap_or(0),
            )),
            Some(v) if v["op"] == "snapshot" => serde_json::to_vec(&b.engine),
            Some(v) => match serde_json::from_value::<Command>(v) {
                Ok(command) => {
                    b.engine.command(command);
                    serde_json::to_vec(&b.engine)
                }
                Err(_) => return 0,
            },
            None => return 0,
        }
        .unwrap_or_default();
        b.output.len()
    })
}
