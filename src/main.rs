mod distro;
mod t9;
mod terminal;

use gtk::prelude::*;
use gtk::Application;

fn main() {
    let app = Application::builder()
        .application_id("com.github.glavo")
        .build();

    app.connect_activate(terminal::build_ui);
    app.run();
}
