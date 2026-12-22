mod window;

use adw::prelude::*;

fn main() {
    let app = adw::Application::builder()
        .application_id("io.github.vinsofc.waitline")
        .build();

    app.connect_activate(|app| {
    		adw::gtk::Window::set_default_icon_name("io.github.vinsofc.waitline");
      
        window::new(app);
    });

    app.run();
}
