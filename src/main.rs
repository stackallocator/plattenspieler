use audiotags::Tag;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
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
    current_metadata: Metadata,

    show_info_box: bool,
}

struct Metadata {
    name: String,
    album: String,
    artist: String,
}

impl Default for Metadata {
    fn default() -> Self {
        Metadata {
            name: "No data".to_string(),
            album: "No data".to_string(),
            artist: "No data".to_string(),
        }
    }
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
            current_metadata: Metadata::default(),
            show_info_box: false,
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

            match Tag::default().read_from_path(path) {
                Ok(t) => {
                    self.current_metadata = Metadata {
                        name: t.title().unwrap().to_string(),
                        album: t.album().unwrap().title.to_string(),
                        artist: t.artist().unwrap().to_string(),
                    }
                }
                Err(_) => self.current_metadata = Metadata::default(),
            }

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
        self.current_metadata = Metadata::default();
    }

    fn show_info(&mut self) {
        self.show_info_box = !self.show_info_box;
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

                KeyCode::Char('i') => app.show_info(),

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

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Plattenspieler "),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    frame.render_stateful_widget(list, area, &mut app.state);

    if app.show_info_box {
        let block = Block::bordered().title(" Song Info ");
        let text = format!(
            "Name: {}\nAlbum: {}\nArist: {}",
            app.current_metadata.name, app.current_metadata.album, app.current_metadata.artist
        );
        let paragraph = Paragraph::new(text).block(block).wrap(Wrap { trim: true });

        let area = centered_rect(60, 20, area);

        frame.render_widget(Clear, area);
        frame.render_widget(paragraph, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
