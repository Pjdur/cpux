use cpux::app::{App, AppContext};
use cpux::button::Button;
use cpux::layouts::Column;
use cpux::text::Text;
use cpux::load_font;
use std::time::{Instant, Duration};

fn main() {
    let font = load_font("assets/arial.ttf");
    let mut app = App::new("CPUX installer example", 600, 400);

    let mut current_pct = 0.0;
    let mut last_update = Instant::now();
    let update_interval = Duration::from_millis(100); // Update 10 times per second

    let header = Text::new("CPUX installer", font.clone()).with_size(36.0);
    let percentage_widget = Text::new("0%", font.clone()).with_id("percentage");
    let start_button = Button::new("Start Installer", font.clone()).with_id("start");

    let column = Column::new()
        .at(50, 50)
        .with_spacing(25)
        .add(header)
        .add(percentage_widget)
        .add(start_button);

    app.set_root(column);

    app.run(move |ui: &mut AppContext| {
        
        // If clicked, start animating
        if ui.was_clicked("start") && current_pct < 1.0 {
            ui.is_animating = true;
            if let Some(button) = ui.find_widget_mut::<Button>("start") {
                button.label = "Installing...".to_string();
            }
        }

        // Only update if enough time has passed
        if ui.is_animating && last_update.elapsed() >= update_interval {
            current_pct += 5.0;
            last_update = Instant::now();

            if current_pct >= 10090.0 {
                current_pct = 10000.0;
                ui.is_animating = false;

                if let Some(button) = ui.find_widget_mut::<Button>("start") {
                    button.label = "Finished!".to_string();
                }
            }

            if let Some(tex) = ui.find_widget_mut::<Text>("percentage") {
                tex.content = format!("{}%", current_pct as u32);
            }
        }
    });
}