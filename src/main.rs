#![warn(
  absolute_paths_not_starting_with_crate,
  redundant_imports,
  redundant_lifetimes,
  future_incompatible,
  deprecated_in_future,
  missing_copy_implementations,
  missing_debug_implementations
)]

extern crate abyss;
extern crate ahash;
extern crate chrono;
extern crate cleverbot;
extern crate cleverbot_logs;
extern crate colored;
extern crate const_random;
extern crate feed_machine;
extern crate float_ord;
extern crate fs_err;
extern crate futures;
extern crate itertools;
#[macro_use]
extern crate log;
extern crate melody_commander;
extern crate melody_connect_four;
extern crate melody_flag;
extern crate melody_framework;
extern crate melody_logger;
extern crate melody_random;
extern crate melody_ratelimiter;
extern crate poise;
extern crate rand;
extern crate regex;
extern crate reqwest;
#[macro_use]
extern crate serde;
extern crate serenity;
extern crate singlefile;
extern crate singlefile_formats;
extern crate songbird;
extern crate symphonia;
#[macro_use]
extern crate thiserror;
extern crate tokio;
extern crate tracing;
extern crate uord;
extern crate url;

#[allow(unused)]
#[macro_export]
macro_rules! println {
  ($($tt:tt)*) => (info!($($tt)*));
}

pub(crate) mod commands;
pub(crate) mod data;
pub(crate) mod error;
pub(crate) mod features;
pub(crate) mod handler;
pub(crate) mod logging;
pub(crate) mod prelude;
pub(crate) mod utils;

use melody_readline::{DefaultEditorPrompter, LineHandlerInput};
use melody_readline::rustyline::DefaultEditor;
use tokio::sync::mpsc::UnboundedReceiver as AsyncUnboundedReceiver;

pub const BUILD_ID: u64 = const_random::const_random!(u64);
pub const BUILD_DATE: &str = abyss::macros::build_chrono_datetime_local_fixed_format!("%-d %b %Y %-H:%M:%S %z");
pub const BUILD_GIT_HASH: &str = abyss::macros::git_hash_short!();

fn main() {
  abyss::sys::set_current_dir_to_exe_dir().expect("unable to set root dir");
  let (editor_sender, editor_receiver) = tokio::sync::mpsc::unbounded_channel();
  let mut editor_prompter = DefaultEditorPrompter::new("> ", editor_sender, DefaultEditor::new().unwrap());
  crate::logging::setup(&mut editor_prompter).expect("failed to setup logger");
  let editor_prompter_handle = editor_prompter.spawn();

  trace!("Initializing...");
  run(editor_receiver);
  drop(editor_prompter_handle);
}

#[tokio::main]
async fn run(event_reciever: AsyncUnboundedReceiver<LineHandlerInput>) {
  match crate::handler::launch(event_reciever).await {
    Err(error) => error!("{error}"),
    Ok(()) => ()
  };
}
