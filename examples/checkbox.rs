use cpux::app::{App, AppContext};
use cpux::button::Button;
use cpux::checkbox::Checkbox;
use cpux::layouts::{Column, Row};
use cpux::text::Text;
use cpux::load_font;

fn main() {
    let font = load_font("assets/arial.ttf");
    let mut app = App::new("CPUX Installer", 640, 420);

    let title = Text::new("Welcome to the CPUX Installer", font.clone()).with_size(30.0);
    let description = Text::new(
        "Review and accept the terms before starting installation.",
        font.clone(),
    )
    .with_size(20.0);

    let terms_row = Row::new()
        .with_spacing(10)
        .add(Checkbox::new().with_id("accept_terms"))
        .add(Text::new("I accept the terms and conditions", font.clone()).with_size(20.0));

    let install_button = Button::new("Install", font.clone())
        .with_id("install")
        .with_size(140, 44);
    let status = Text::new("", font.clone())
        .with_id("status")
        .with_size(20.0);

    let page = Column::new()
        .at(40, 40)
        .with_spacing(24)
        .add(title)
        .add(description)
        .add(terms_row)
        .add(install_button)
        .add(status);

    app.set_root(page);

    app.run(|ui: &mut AppContext| {
        if ui.was_clicked("install") {
            let accepted = ui
                .find_widget_mut::<Checkbox>("accept_terms")
                .map(|checkbox| checkbox.checked)
                .unwrap_or(false);

            if let Some(status) = ui.find_widget_mut::<Text>("status") {
                status.content = if accepted {
                    "Terms accepted. Ready to install!".to_string()
                } else {
                    "Please accept the terms before installing.".to_string()
                };
            }
        }
    });
}
