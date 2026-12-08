pub extern crate abyss;
pub extern crate log;
pub extern crate rustyline;

use abyss::logging::OutputMut;
use abyss::externs::bytemuck::TransparentWrapper;
use rustyline::{Editor, Helper, ExternalPrinter};
use rustyline::error::ReadlineError;
use rustyline::history::{DefaultHistory, History};
#[cfg(feature = "tokio")]
use tokio::sync::mpsc::UnboundedSender as AsyncUnboundedSender;

use std::thread::{self, JoinHandle};
use std::sync::mpsc::Sender;



pub type DefaultEditorPrompter<L> = EditorPrompter<L, (), DefaultHistory>;

#[derive(Debug)]
pub struct EditorPrompter<L, H: Helper, I: History> {
  prompt: &'static str,
  line_handler: L,
  editor: Editor<H, I>
}

impl<L, H, I> EditorPrompter<L, H, I>
where H: Helper, I: History {
  pub fn new(prompt: &'static str, line_handler: L, editor: Editor<H, I>) -> Self {
    EditorPrompter { prompt, line_handler, editor }
  }

  pub fn create_external_printer(&mut self) -> Result<impl ExternalPrinter + Send + Sync + 'static, ReadlineError> {
    self.editor.create_external_printer()
  }
}

impl<L, H, I> EditorPrompter<L, H, I>
where L: LineHandler, H: Helper, I: History {
  pub fn run(mut self) -> ! {
    loop {
      self.line_handler.on(self.editor.readline(self.prompt));
    }
  }

  pub fn spawn(self) -> JoinHandle<!>
  where L: Send + 'static, H: Send + 'static, I: Send + 'static {
    thread::spawn(move || self.run())
  }
}

pub type LineHandlerInput = Result<String, ReadlineError>;

pub trait LineHandler {
  fn on(&mut self, input: LineHandlerInput);
}

impl LineHandler for Sender<LineHandlerInput> {
  fn on(&mut self, input: LineHandlerInput) {
    self.send(input).expect("failed to send a captured line through channel");
  }
}

#[cfg(feature = "tokio")]
impl LineHandler for AsyncUnboundedSender<LineHandlerInput> {
  fn on(&mut self, input: LineHandlerInput) {
    self.send(input).expect("failed to send a captured line through channel");
  }
}

impl<T> LineHandler for T where T: FnMut(LineHandlerInput) {
  fn on(&mut self, input: LineHandlerInput) {
    (self)(input);
  }
}



#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputExternalPrinter<EP: ?Sized>(pub EP);

unsafe impl<EP: ?Sized> TransparentWrapper<EP> for OutputExternalPrinter<EP> {}

impl<EP: ?Sized> OutputExternalPrinter<EP> {
  pub const fn new(external_printer: EP) -> Self
  where EP: Sized, Self: OutputMut {
    OutputExternalPrinter(external_printer)
  }
}

impl<EP: ExternalPrinter + Send + Sync> OutputMut for OutputExternalPrinter<EP> {
  type Error = ReadlineError;

  fn enabled(&mut self, _: &log::Metadata) -> bool {
    false
  }

  fn log(&mut self, record: &log::Record) -> Result<(), Self::Error> {
    self.0.print(record.args().to_string())
  }

  fn flush(&mut self) -> Result<(), Self::Error> {
    Ok(())
  }
}
