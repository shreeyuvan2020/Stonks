mod data;
use color_eyre::owo_colors::colors::Magenta;
use crossterm::event::{self, Event};
use ratatui::style::{Style, Stylize};
use ratatui::{DefaultTerminal, Frame};
use ratatui::symbols;
use ratatui::widgets::{Axis, Block, Chart, Dataset, GraphType};
fn main() -> color_eyre::Result<()>{
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result.map_err(Into::into)
}
fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()>{
    loop {
        terminal.draw(render)?;
        if matches!(event::read()?, Event::Key(_)) {
            break Ok(());
        }
    }
}
fn render(frame: &mut Frame) {

}
fn render_day_chart() {
    let chart_data = data::chart_making("AAPL", "1d", "15m");
    let datasets = vec![
        Dataset::default().name("data").marker(symbols::Marker::Braille).graph_type(GraphType::Line).style(Style::default().light_blue()).data(chart_data.data.as_slice())
    ];
    let x_axis = Axis::default().title("Time").style(Style::default());
    let mut highbound = 0.0;
    match chart_data.intervals.last() {
        Some(high_bound) => highbound = *high_bound as f64,
        None => println!("last aint there")
    }
    let mut lowbound = 0.0;
    match chart_data.intervals.first() {
        Some(low_bound) => lowbound = *low_bound as f64,
        None => println!("first aint there")
    }
    let y_axis = Axis::default().title("Price".red()).style(Style::default().white()).bounds([lowbound, highbound]).labels(chart_data.intervals);

}