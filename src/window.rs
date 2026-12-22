use adw::prelude::*;
use std::fmt::Write;
use std::time::Duration;

use adw::glib;

fn format_bytes(bytes: u64, unit_type: byte_unit::UnitType) -> byte_unit::AdjustedByte {
    byte_unit::Byte::from_u64(bytes).get_appropriate_unit(unit_type)
}

pub fn new(app: &adw::Application) {
    let toolbar = adw::ToolbarView::new();
    let top_bar = adw::HeaderBar::new();

    let add_button = adw::gtk::Button::builder()
        .icon_name("list-add-symbolic")
        .build();

    let about_button = adw::gtk::Button::builder()
        .icon_name("help-about-symbolic")
        .build();

    top_bar.pack_start(&add_button);
    top_bar.pack_end(&about_button);

    let content_box = adw::gtk::Box::builder()
        .orientation(adw::gtk::Orientation::Vertical)
        .spacing(16)
        .margin_start(16)
        .margin_top(16)
        .margin_end(16)
        .margin_bottom(16)
        .build();

    let hero_box = adw::gtk::Box::builder()
        .orientation(adw::gtk::Orientation::Vertical)
        .margin_start(76)
        .margin_top(76)
        .margin_end(76)
        .margin_bottom(76)
        .build();

    let hero_estimated_title = adw::gtk::Label::builder()
        .label("Estimated Time")
        .css_classes(["dim-label"])
        .build();

    let hero_estimated_value = adw::gtk::Label::builder()
        .label("-")
        .ellipsize(adw::gtk::pango::EllipsizeMode::End)
        .css_classes(["number", "title-1"])
        .build();

    let hero_estimated_subtitle = adw::gtk::Label::builder()
        .label("-")
        .css_classes(["dim-label", "caption"])
        .build();

    hero_box.append(&hero_estimated_title);
    hero_box.append(&hero_estimated_value);
    hero_box.append(&hero_estimated_subtitle);

    let info_box = adw::gtk::Box::new(adw::gtk::Orientation::Vertical, 16);

    let make_row = |title: &str| {
        let row = adw::ActionRow::builder().title(title).build();
        let value = adw::gtk::Label::builder()
            .label("-")
            .css_classes(["heading"])
            .build();
        row.add_suffix(&value);
        (row, value)
    };

    let details_group_1 = adw::PreferencesGroup::new();
    let (details_file_size, details_file_size_value) = make_row("File Size");
    let (details_binary_size, details_binary_size_value) = make_row("Binary Size");
    details_group_1.add(&details_file_size);
    details_group_1.add(&details_binary_size);

    let details_group_2 = adw::PreferencesGroup::new();
    let (details_measured_speed, details_measured_speed_value) = make_row("Measured Speed");
    let (details_rated_speed, details_rated_speed_value) = make_row("Rated Speed");
    details_group_2.add(&details_measured_speed);
    details_group_2.add(&details_rated_speed);

    let details_group_3 = adw::PreferencesGroup::new();
    let (details_medium, details_medium_value) = make_row("Medium");
    let (details_mode, details_mode_value) = make_row("Mode");
    details_group_3.add(&details_medium);
    details_group_3.add(&details_mode);

    info_box.append(&details_group_1);
    info_box.append(&details_group_2);
    info_box.append(&details_group_3);

    let info_clamp = adw::Clamp::builder()
        .maximum_size(600)
        .child(&info_box)
        .build();

    content_box.append(&hero_box);
    content_box.append(&info_clamp);

    toolbar.add_top_bar(&top_bar);
    toolbar.set_content(Some(&content_box));

    let app_window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Waitline")
        .content(&toolbar)
        .default_width(500)
        .build();

    about_button.connect_clicked(adw::glib::clone!(
        #[weak]
        app_window,
        move |_| {
            let about_dialog = adw::AboutDialog::builder()
                .application_icon("io.github.vinsofc.waitline")
                .application_name("Waitline")
                .version("0.1.0")
                .developer_name("vinsofc")
                .website("https://github.com/vinsofc/waitline")
                .support_url("https://github.com/vinsofc/waitline/discussions")
                .issue_url("https://github.com/vinsofc/waitline/issues")
                .copyright("© 2026 vinsofc")
                .license_type(adw::gtk::License::Gpl30)
                .presentation_mode(adw::DialogPresentationMode::Floating)
                .build();

            about_dialog.present(Some(&app_window));
        }
    ));

    add_button.connect_clicked(adw::gtk::glib::clone!(
        #[weak]
        app_window,
        #[weak]
        hero_estimated_value,
        #[weak]
        hero_estimated_subtitle,
        #[weak]
        details_file_size_value,
        #[weak]
        details_binary_size_value,
        #[weak]
        details_measured_speed_value,
        #[weak]
        details_rated_speed_value,
        #[weak]
        details_medium_value,
        #[weak]
        details_mode_value,
        move |_| {
            let calculate_dialog = adw::PreferencesDialog::builder().title("Calculate").build();
            let calculate_page = adw::PreferencesPage::new();
            let input_group = adw::PreferencesGroup::new();

            let input_file_size = adw::SpinRow::builder()
                .title("File Size")
                .numeric(true)
                .digits(2)
                .adjustment(&adw::gtk::Adjustment::new(
                    0.0, 0.0, 10_000.0, 0.01, 1.0, 0.0,
                ))
                .build();

            let input_file_size_unit = adw::ComboRow::builder()
                .title("Size Unit")
                .model(&adw::gtk::StringList::new(&["B", "KB", "MB", "GB", "TB"]))
                .selected(0)
                .build();

            let input_measured_speed = adw::SpinRow::builder()
                .title("Measured Speed")
                .numeric(true)
                .digits(2)
                .adjustment(&adw::gtk::Adjustment::new(
                    0.0, 0.0, 10_000.0, 0.01, 1.0, 0.0,
                ))
                .build();

            let input_measured_speed_unit = adw::ComboRow::builder()
                .title("Measured Speed Unit")
                .model(&adw::gtk::StringList::new(&[
                    "B/s", "KB/s", "MB/s", "GB/s", "TB/s",
                ]))
                .selected(0)
                .build();

            let input_medium = adw::ComboRow::builder()
                .title("Medium")
                .model(&adw::gtk::StringList::new(&["Network", "Local"]))
                .selected(0)
                .build();

            let input_mode = adw::ComboRow::builder()
                .title("Mode")
                .model(&adw::gtk::StringList::new(&["Download", "Upload"]))
                .selected(0)
                .build();

            input_group.add(&input_file_size);
            input_group.add(&input_file_size_unit);
            input_group.add(&input_measured_speed);
            input_group.add(&input_measured_speed_unit);
            input_group.add(&input_medium);
            input_group.add(&input_mode);

            let calculate_group = adw::PreferencesGroup::new();
            let calculate_button = adw::gtk::Button::builder()
                .label("Calculate")
                .halign(adw::gtk::Align::Center)
                .css_classes(["suggested-action", "pill"])
                .build();

            calculate_group.add(&calculate_button);
            calculate_page.add(&input_group);
            calculate_page.add(&calculate_group);
            calculate_dialog.add(&calculate_page);

            calculate_button.connect_clicked(adw::glib::clone!(
                #[weak]
                calculate_dialog,
                #[weak]
                hero_estimated_value,
                #[weak]
                hero_estimated_subtitle,
                #[weak]
                input_file_size,
                #[weak]
                input_file_size_unit,
                #[weak]
                input_measured_speed,
                #[weak]
                input_measured_speed_unit,
                #[weak]
                input_medium,
                #[weak]
                input_mode,
                #[weak]
                details_file_size_value,
                #[weak]
                details_binary_size_value,
                #[weak]
                details_measured_speed_value,
                #[weak]
                details_rated_speed_value,
                #[weak]
                details_medium_value,
                #[weak]
                details_mode_value,
                move |_| {
                    let file_bytes_f64 = input_file_size.value()
                        * 1_000_f64.powi(input_file_size_unit.selected() as i32);
                    let speed_bytes_f64 = input_measured_speed.value()
                        * 1_000_f64.powi(input_measured_speed_unit.selected() as i32);

                    let file_bytes = file_bytes_f64.round() as u64;
                    let speed_bytes = speed_bytes_f64.round() as u64;

                    let secs = if speed_bytes_f64 > 0.0 {
                        (file_bytes_f64 / speed_bytes_f64).round() as u64
                    } else {
                        0
                    };

                    let file_dec = format_bytes(file_bytes, byte_unit::UnitType::Decimal);
                    let file_bin = format_bytes(file_bytes, byte_unit::UnitType::Binary);
                    let speed_dec = format_bytes(speed_bytes, byte_unit::UnitType::Decimal);
                    let speed_bits = byte_unit::Bit::from_u64(speed_bytes.saturating_mul(8))
                        .get_appropriate_unit(byte_unit::UnitType::Decimal);

                    let mut buf = String::with_capacity(64);

                    let _ = write!(buf, "{}", humantime::format_duration(Duration::from_secs(secs)));
                    hero_estimated_value.set_label(&buf);

                    buf.clear();
                    let _ = write!(buf, "{file_dec:.2} at {speed_dec:.2}/s");
                    hero_estimated_subtitle.set_label(&buf);

                    buf.clear();
                    let _ = write!(buf, "{file_dec:.2}");
                    details_file_size_value.set_label(&buf);

                    buf.clear();
                    let _ = write!(buf, "{file_bin:.2}");
                    details_binary_size_value.set_label(&buf);

                    buf.clear();
                    let _ = write!(buf, "{speed_dec:.2}/s");
                    details_measured_speed_value.set_label(&buf);

                    buf.clear();
                    let _ = write!(buf, "{speed_bits:.2}ps");
                    details_rated_speed_value.set_label(&buf);

                    details_medium_value.set_label(if input_medium.selected() == 1 {
                        "Local"
                    } else {
                        "Network"
                    });

                    details_mode_value.set_label(if input_mode.selected() == 1 {
                        "Upload"
                    } else {
                        "Download"
                    });

                    calculate_dialog.close();
                }
            ));

            calculate_dialog.present(Some(&app_window));
        }
    ));

    app_window.present();
}
