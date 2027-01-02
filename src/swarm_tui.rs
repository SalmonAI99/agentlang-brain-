use super::*;
use std::{
    fmt::Write as _,
    io,
    time::{Duration, Instant},
};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend, TestBackend},
    buffer::Buffer,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame, Terminal,
};

const TOTAL_NODES: usize = (LOCATION_COUNT + ANT_COUNT) as usize;

struct TuiModel {
    brain: Brain,
    rng: XorShift32,
    owner: String,
    round: usize,
    stats: Vec<RoundStats>,
    last_paths: Vec<Vec<u32>>,
    selected: usize,
    running: bool,
}

impl TuiModel {
    fn new(owner: &str) -> Self {
        let brain = Brain::build_quiet("2027/1/2", owner);
        build_graph(&brain);
        Self {
            brain,
            rng: XorShift32::new(0x12345678),
            owner: owner.to_string(),
            round: 0,
            stats: Vec::new(),
            last_paths: Vec::new(),
            selected: 0,
            running: true,
        }
    }

    fn reset(&mut self) {
        let owner = self.owner.clone();
        *self = Self::new(&owner);
    }

    fn step(&mut self) {
        if self.round >= ROUNDS {
            self.running = false;
            return;
        }
        let (stats, paths) = run_round_with_paths(&self.brain, self.round + 1, &mut self.rng);
        self.round = stats.round;
        self.stats.push(stats);
        self.last_paths = paths;
        if self.round >= ROUNDS {
            self.running = false;
        }
    }

    fn status(&self) -> &'static str {
        if self.round >= ROUNDS {
            "CONVERGED"
        } else if self.running {
            "RUNNING"
        } else {
            "PAUSED"
        }
    }

    fn select_right(&mut self) {
        self.selected = (self.selected + 1) % TOTAL_NODES;
    }

    fn select_left(&mut self) {
        self.selected = (self.selected + TOTAL_NODES - 1) % TOTAL_NODES;
    }
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), cursor::Show, LeaveAlternateScreen);
    }
}

fn panel(title: &str, color: Color) -> Block<'static> {
    Block::default()
        .title(title.to_string())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color))
}

fn world_text(model: &TuiModel) -> String {
    let mut text = String::new();
    writeln!(
        text,
        "S: 0 -[{}]-> 1 -[{}]-> 5 GOAL",
        edge_weight(&model.brain, 0, 1),
        edge_weight(&model.brain, 1, 5)
    )
    .unwrap();
    writeln!(
        text,
        "L: 0 -[{}]-> 2 -[{}]-> 3 -[{}]-> 4 -[{}]-> 5",
        edge_weight(&model.brain, 0, 2),
        edge_weight(&model.brain, 2, 3),
        edge_weight(&model.brain, 3, 4),
        edge_weight(&model.brain, 4, 5)
    )
    .unwrap();
    writeln!(text, "S=short L=long; numbers=pheromone\n").unwrap();
    writeln!(text, "ANT ROUTES (last round)").unwrap();

    if model.last_paths.is_empty() {
        writeln!(text, "  no rounds yet").unwrap();
    } else {
        for (index, path) in model.last_paths.iter().enumerate() {
            let route = path
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(">");
            writeln!(text, "  {}: {}", FIRST_ANT_ID + index as u32, route).unwrap();
        }
    }

    text
}

fn brain_text(model: &TuiModel) -> String {
    let metadata = model.brain.metadata();
    let latest = model.stats.last();
    let short = latest.map(|stats| stats.short.to_string()).unwrap_or_else(|| "-".to_string());
    let long = latest.map(|stats| stats.long.to_string()).unwrap_or_else(|| "-".to_string());
    format!(
        "owner: {}\ntime: {}\nnodes: {}\nnext alloc ID: {}\nround: {}/{}\nstatus: {}\nshort/long: {}/{}",
        metadata.owner,
        metadata.time_stamp,
        metadata.nodes,
        metadata.next_node_id,
        model.round,
        ROUNDS,
        model.status(),
        short,
        long
    )
}

fn links_text(links: &[Link]) -> String {
    if links.is_empty() {
        return "-".to_string();
    }
    links
        .iter()
        .map(|link| format!("{} -[{}]-> {}", link.src.id, link.weight, link.des.id))
        .collect::<Vec<_>>()
        .join("\n")
}

fn selected_text(model: &TuiModel) -> String {
    let id = model.selected as u32;
    if id < LOCATION_COUNT {
        let node = model.brain.get(id);
        let incoming: Vec<String> = EDGES
            .iter()
            .filter(|(_, des)| *des == id)
            .map(|(src, des)| {
                format!(
                    "{} -[{}]-> {}",
                    src,
                    edge_weight(&model.brain, *src, *des),
                    des
                )
            })
            .collect();
        let ants: Vec<String> = (FIRST_ANT_ID..FIRST_ANT_ID + ANT_COUNT)
            .filter(|ant_id| ant_position(&model.brain, *ant_id) == id)
            .map(|ant_id| ant_id.to_string())
            .collect();
        format!(
            "id: {} (location)\nout:\n{}\nin:\n{}\nants: {}",
            id,
            links_text(&node.links),
            if incoming.is_empty() { "-".to_string() } else { incoming.join("\n") },
            if ants.is_empty() { "-".to_string() } else { ants.join(" ") }
        )
    } else {
        let position = ant_position(&model.brain, id);
        let location = model.brain.get(position);
        format!(
            "id: {} (ant)\nat: {} location\nchoices:\n{}",
            id,
            position,
            links_text(&location.links)
        )
    }
}

fn history_text(model: &TuiModel) -> String {
    let mut text = String::from("round  short  long  0->1     0->2\n");
    if model.stats.is_empty() {
        text.push_str("no rounds yet");
        return text;
    }
    for stats in model.stats.iter().skip(model.stats.len().saturating_sub(6)) {
        writeln!(
            text,
            "{:>5}  {:>5}  {:>4}  {:>8}  {:>8}",
            stats.round, stats.short, stats.long, stats.short_weight, stats.long_weight
        )
        .unwrap();
    }
    text
}

fn render(frame: &mut Frame, model: &TuiModel) {
    let rows = Layout::vertical([
        Constraint::Length(5),
        Constraint::Min(10),
        Constraint::Length(10),
    ])
    .split(frame.area());
    let status_color = match model.status() {
        "RUNNING" => Color::Green,
        "PAUSED" => Color::Yellow,
        _ => Color::Cyan,
    };
    let header = Paragraph::new(vec![
        Line::from(Span::styled(
            "AgentLang Swarm TUI",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("SPACE pause | LEFT/RIGHT node | R reset | Q quit"),
        Line::from(Span::styled(
            format!("{} | round {}/{}", model.status(), model.round, ROUNDS),
            Style::default().fg(status_color),
        )),
    ])
    .block(panel(" Controls ", Color::Cyan));
    frame.render_widget(header, rows[0]);

    let columns = Layout::horizontal([
        Constraint::Percentage(64),
        Constraint::Percentage(36),
    ])
    .split(rows[1]);
    frame.render_widget(
        Paragraph::new(world_text(model))
            .block(panel(" Swarm World ", Color::Green))
            .wrap(Wrap { trim: false }),
        columns[0],
    );

    let right = Layout::vertical([Constraint::Length(10), Constraint::Min(5)]).split(columns[1]);
    frame.render_widget(
        Paragraph::new(brain_text(model)).block(panel(" Brain ", Color::Yellow)),
        right[0],
    );
    frame.render_widget(
        Paragraph::new(selected_text(model))
            .block(panel(" Relationships ", Color::Magenta))
            .wrap(Wrap { trim: false }),
        right[1],
    );
    frame.render_widget(
        Paragraph::new(history_text(model)).block(panel(" Rounds ", Color::Blue)),
        rows[2],
    );
}

fn draw<B: Backend>(terminal: &mut Terminal<B>, model: &TuiModel) -> Result<(), B::Error> {
    terminal.draw(|frame| render(frame, model)).map(|_| ())
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    model: &mut TuiModel,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut last_step = Instant::now();
    loop {
        draw(terminal, model)?;
        if event::poll(Duration::from_millis(80))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char(' ') => {
                        if model.round < ROUNDS {
                            model.running = !model.running;
                        }
                    }
                    KeyCode::Char('r') => {
                        model.reset();
                        last_step = Instant::now();
                    }
                    KeyCode::Right => model.select_right(),
                    KeyCode::Left => model.select_left(),
                    _ => {}
                }
            }
        }
        if model.running && last_step.elapsed() >= Duration::from_millis(350) {
            model.step();
            last_step = Instant::now();
        }
    }
    Ok(())
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut model = TuiModel::new("swarm-tui");
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;
    let _guard = TerminalGuard;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    event_loop(&mut terminal, &mut model)
}

fn buffer_text(buffer: &Buffer) -> String {
    let area = buffer.area;
    let mut text = String::new();
    for y in area.y..area.y + area.height {
        let mut line = String::new();
        for x in area.x..area.x + area.width {
            line.push_str(buffer[(x, y)].symbol());
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

pub fn snapshot() -> Result<(), Box<dyn std::error::Error>> {
    let mut model = TuiModel::new("swarm-snapshot");
    for _ in 0..8 {
        model.step();
    }
    model.running = false;
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend)?;
    draw(&mut terminal, &model)?;
    print!("{}", buffer_text(terminal.backend().buffer()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_world_brain_and_relationships() {
        let mut model = TuiModel::new("swarm-test");
        model.step();
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        draw(&mut terminal, &model).unwrap();
        let text = buffer_text(terminal.backend().buffer());

        for expected in [
            "Swarm World",
            "Brain",
            "owner: swarm-test",
            "Relationships",
            "Rounds",
            "0 -[",
        ] {
            assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
        }
        let metadata = model.brain.metadata();
        assert_eq!(metadata.nodes, TOTAL_NODES);
        assert_eq!(metadata.owner, "swarm-test");
    }

    #[test]
    fn stops_at_the_round_limit() {
        let mut model = TuiModel::new("swarm-test");
        model.round = ROUNDS - 1;
        model.step();
        assert_eq!(model.round, ROUNDS);
        assert_eq!(model.status(), "CONVERGED");
        assert!(!model.running);
    }
}
