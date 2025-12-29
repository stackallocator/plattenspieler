use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState},
};
use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink};
use std::{
    error::Error,
    fs::{self, File},
    io,
    path::Path,
};

struct App {
    items: Vec<String>,
    state: ListState,
    stream: OutputStream,
    current_sink: Option<Sink>,
}

impl App {
    fn new() -> Result<Self, Box<dyn Error>> {
        let stream = OutputStreamBuilder::open_default_stream().unwrap();

        let items: Vec<String> = fs::read_dir(".")?
            .filter_map(|entry| entry.ok().and_then(|e| e.file_name().into_string().ok()))
            .collect();

        let mut state = ListState::default();
        if !items.is_empty() {
            state.select(Some(0));
        }

        Ok(Self {
            items,
            state,
            stream,
            current_sink: None,
        })
    }

    fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.items.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    fn previous(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.items.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    fn play_selected(&mut self) {
        if let Some(index) = self.state.selected() {
            let filename = &self.items[index];
            let path = Path::new(filename);

            let file = match File::open(path) {
                Ok(f) => f,
                Err(_) => return,
            };

            let source = match Decoder::try_from(file) {
                Ok(s) => s,
                Err(_) => return,
            };

            let sink = Sink::connect_new(self.stream.mixer());
            sink.append(source);
            self.current_sink = Some(sink);
        }
    }

    fn stop_music(&mut self) {
        self.current_sink = None;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new()?;

    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char('j') => app.next(),
                KeyCode::Char('k') => app.previous(),

                KeyCode::Char(' ') => app.play_selected(),

                KeyCode::Char('s') => app.stop_music(),

                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let items: Vec<ListItem> = app
        .items
        .iter()
        .map(|filename| ListItem::new(filename.as_str()))
        .collect();

    let title = if app
        .current_sink
        .as_ref()
        .map(|s| !s.empty())
        .unwrap_or(false)
    {
        " Plattenspieler (Playing) - Press 's' to stop "
    } else {
        " Plattenspieler (Stopped) "
    };

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, area, &mut app.state);
}
