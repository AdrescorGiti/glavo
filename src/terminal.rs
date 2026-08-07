use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box, CssProvider, Entry, Label};
use gtk::gdk::Key;
use gtk::glib;
use std::rc::Rc;
use std::cell::RefCell;
use vte4::prelude::*;

use crate::t9::T9Engine;

struct AppState {
    bg_alpha: f64,
    bg_color: String,
    font_size: i32,
    history: Vec<String>,
    history_idx: usize,
    
    t9_matches: Vec<String>,
    t9_active: bool,
    t9_selected: usize,
}

fn apply_css(provider: &CssProvider, state: &AppState) {
    let r = u8::from_str_radix(&state.bg_color[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&state.bg_color[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&state.bg_color[4..6], 16).unwrap_or(0);
    let a = state.bg_alpha;

    let css = format!(
        "window {{ background-color: transparent; }}
        
        #main_box {{
            background-color: rgba({r}, {g}, {b}, {a});
            background-image: radial-gradient(ellipse at center, rgba(255,255,255,0.07) 0%, rgba(0,0,0,0.15) 100%);
        }}
        
        vte-terminal {{ background-color: transparent; }}
        
        #input_container {{ padding: 10px 14px; background-color: rgba(0, 0, 0, 0.4); border-top: 1px solid rgba(255, 255, 255, 0.15); box-shadow: 0px -4px 15px rgba(0,0,0,0.2); }}
        entry {{ background-color: transparent; color: #ffffff; font-family: 'Fira Code', 'JetBrains Mono', monospace; font-size: 15px; border: none; box-shadow: none; outline: none; padding: 0px; margin: 0px; min-height: 20px; caret-color: #00ffcc; }}
        entry selection {{ background-color: rgba(224, 224, 224, 0.9); color: #151515; }}
        
        .t9-option {{
            padding: 4px 10px;
            color: #aaaaaa;
            background-color: rgba(0, 0, 0, 0.6);
            border: 1px solid rgba(255, 255, 255, 0.1);
            border-radius: 6px;
            font-family: 'Fira Code', 'JetBrains Mono', monospace;
            font-size: 14px;
            cursor: pointer; 
        }}
        .t9-option.selected {{
            background-color: #ffffff;
            color: #000000;
            border-color: #ffffff;
            font-weight: bold;
        }}"
    );
    provider.load_from_data(&css);
}

fn setup_t9_click(label: &Label, entry: &Entry, t9_box: &Box, state: &Rc<RefCell<AppState>>) {
    label.set_cursor_from_name(Some("pointer")); 
    let gesture = gtk::GestureClick::new();
    let e = entry.clone();
    let b = t9_box.clone();
    let s = state.clone();
    let l = label.clone();
    
    gesture.connect_pressed(move |_, n, _, _| {
        if n == 1 {
            let txt = l.text().to_string();
            if !txt.is_empty() {
                e.set_text(&txt);
                e.set_position(-1);
                b.set_visible(false);
                s.borrow_mut().t9_active = false;
                e.grab_focus();
            }
        }
    });
    label.add_controller(gesture);
}

pub fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    
    let mut history = Vec::new();
    if let Some(mut home) = dirs::home_dir() {
        home.push(".bash_history");
        if let Ok(hist) = std::fs::read_to_string(home) {
            for line in hist.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    history.push(trimmed.to_string());
                }
            }
        }
    }
    let history_len = history.len();
    
    let app_state = Rc::new(RefCell::new(AppState {
        bg_alpha: 0.75,
        bg_color: "000000".to_string(),
        font_size: 14,
        history,
        history_idx: history_len,
        t9_matches: Vec::new(),
        t9_active: false,
        t9_selected: 0,
    }));

    apply_css(&provider, &app_state.borrow());
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Glavo")
        .default_width(900)
        .default_height(600)
        .build();

    let vbox = Box::new(gtk::Orientation::Vertical, 0);
    vbox.set_widget_name("main_box");
    window.set_child(Some(&vbox));

    let terminal = vte4::Terminal::new();
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);
    
    let clear_color = gtk::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0);
    terminal.set_color_background(&clear_color);
    terminal.set_color_cursor(Some(&clear_color));
    terminal.set_cursor_blink_mode(vte4::CursorBlinkMode::Off);
    
    let glassy_text = gtk::gdk::RGBA::new(0.95, 0.95, 0.95, 0.95);
    terminal.set_color_foreground(&glassy_text);
    terminal.set_scrollback_lines(10000);
    
    let font = gtk::pango::FontDescription::from_string(&format!("Fira Code, JetBrains Mono {}", app_state.borrow().font_size));
    terminal.set_font(Some(&font));

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let home = dirs::home_dir().map(|p| p.to_string_lossy().to_string());
    let shell_clone = shell.clone();
    let term_clone_for_spawn = terminal.clone();
    
    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        home.as_deref(),
        &[&shell],
        &[],
        glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gtk::gio::Cancellable>,
        move |res| {
            if res.is_ok() {
                glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
                    if shell_clone.contains("fish") {
                        term_clone_for_spawn.feed_child(b"stty -echo; function fish_prompt; end; function fish_right_prompt; end; function fish_mode_prompt; end; function fish_greeting; end; clear; fastfetch\r");
                    } else {
                        term_clone_for_spawn.feed_child(b"stty -echo; export PS1=''; export PROMPT_COMMAND=''; clear; fastfetch\r");
                    }
                    glib::ControlFlow::Break
                });
            }
        },
    );

    vbox.append(&terminal);

    let t9_box = Box::new(gtk::Orientation::Horizontal, 8);
    t9_box.set_widget_name("t9_box");
    t9_box.set_margin_bottom(8);
    t9_box.set_margin_start(14);
    t9_box.set_visible(false);

    let opt1 = Label::builder().css_classes(["t9-option"]).build();
    let opt2 = Label::builder().css_classes(["t9-option"]).build();
    let opt3 = Label::builder().css_classes(["t9-option"]).build();
    
    t9_box.append(&opt1);
    t9_box.append(&opt2);
    t9_box.append(&opt3);
    
    vbox.append(&t9_box);

    let input_container = Box::new(gtk::Orientation::Horizontal, 0);
    input_container.set_widget_name("input_container");
    let entry = Entry::builder().hexpand(true).build();
    input_container.append(&entry);
    vbox.append(&input_container);

    setup_t9_click(&opt1, &entry, &t9_box, &app_state);
    setup_t9_click(&opt2, &entry, &t9_box, &app_state);
    setup_t9_click(&opt3, &entry, &t9_box, &app_state);

    let t9_engine = Rc::new(T9Engine::new());
    let t9_clone = t9_engine.clone();
    let state_clone = app_state.clone();
    
    let o1_clone = opt1.clone();
    let o2_clone = opt2.clone();
    let o3_clone = opt3.clone();
    let t9_box_clone = t9_box.clone();
    
    entry.connect_changed(move |e| {
        let current_text = e.text().to_string();
        if current_text.ends_with(' ') {
            let parts: Vec<&str> = current_text.trim().split_whitespace().collect();
            if !parts.is_empty() {
                t9_clone.learn_from_help(current_text.trim().to_string());
            }
        }
        
        let matches = t9_clone.get_completions(&current_text);
        let mut st = state_clone.borrow_mut();
        st.t9_matches = matches.clone();
        st.t9_active = false;
        st.t9_selected = 0;
        
        o1_clone.remove_css_class("selected");
        o2_clone.remove_css_class("selected");
        o3_clone.remove_css_class("selected");

        if matches.is_empty() {
            t9_box_clone.set_visible(false);
        } else {
            t9_box_clone.set_visible(true);
            
            o1_clone.set_text(matches.get(0).unwrap_or(&"".to_string()));
            o1_clone.set_visible(matches.len() > 0);
            
            o2_clone.set_text(matches.get(1).unwrap_or(&"".to_string()));
            o2_clone.set_visible(matches.len() > 1);
            
            o3_clone.set_text(matches.get(2).unwrap_or(&"".to_string()));
            o3_clone.set_visible(matches.len() > 2);
        }
    });

    let key_controller = gtk::EventControllerKey::new();
    key_controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    
    let entry_clone = entry.clone();
    let state_clone2 = app_state.clone();
    let provider_clone = provider.clone(); 
    let term_clone = terminal.clone();
    
    let o1_k_clone = opt1.clone();
    let o2_k_clone = opt2.clone();
    let o3_k_clone = opt3.clone();
    let t9_box_k_clone = t9_box.clone();
    
    key_controller.connect_key_pressed(move |_, keyval, _, modifier| {
        let current_text = entry_clone.text().to_string();

        {
            let mut st = state_clone2.borrow_mut();
            if keyval == Key::Escape || keyval == Key::BackSpace {
                if st.t9_active {
                    st.t9_active = false;
                    o1_k_clone.remove_css_class("selected");
                    o2_k_clone.remove_css_class("selected");
                    o3_k_clone.remove_css_class("selected");
                    if keyval == Key::Escape { return glib::Propagation::Stop; }
                }
            }
        }

        if keyval == Key::Tab {
            let mut text_to_insert = None;
            {
                let mut st = state_clone2.borrow_mut();
                if !st.t9_matches.is_empty() {
                    if !st.t9_active {
                        st.t9_active = true;
                        st.t9_selected = 0;
                        o1_k_clone.add_css_class("selected");
                        return glib::Propagation::Stop;
                    } else {
                        if st.t9_selected < st.t9_matches.len() {
                            text_to_insert = Some(st.t9_matches[st.t9_selected].clone());
                        }
                        st.t9_active = false;
                        t9_box_k_clone.set_visible(false);
                    }
                }
            }
            if let Some(txt) = text_to_insert {
                entry_clone.set_text(&txt);
                entry_clone.set_position(-1);
            }
            return glib::Propagation::Stop;
        }

        let mut text_to_insert = None;
        let mut handled = false;
        {
            let mut st = state_clone2.borrow_mut();
            if st.t9_active {
                if keyval == Key::Left {
                    if st.t9_selected > 0 { st.t9_selected -= 1; } 
                    else { st.t9_selected = st.t9_matches.len().saturating_sub(1); }
                    o1_k_clone.remove_css_class("selected");
                    o2_k_clone.remove_css_class("selected");
                    o3_k_clone.remove_css_class("selected");
                    match st.t9_selected {
                        0 => o1_k_clone.add_css_class("selected"),
                        1 => o2_k_clone.add_css_class("selected"),
                        2 => o3_k_clone.add_css_class("selected"),
                        _ => {}
                    }
                    handled = true;
                } else if keyval == Key::Right {
                    if st.t9_selected < st.t9_matches.len().saturating_sub(1) { st.t9_selected += 1; } 
                    else { st.t9_selected = 0; }
                    o1_k_clone.remove_css_class("selected");
                    o2_k_clone.remove_css_class("selected");
                    o3_k_clone.remove_css_class("selected");
                    match st.t9_selected {
                        0 => o1_k_clone.add_css_class("selected"),
                        1 => o2_k_clone.add_css_class("selected"),
                        2 => o3_k_clone.add_css_class("selected"),
                        _ => {}
                    }
                    handled = true;
                } else if keyval == Key::Return || keyval == Key::KP_Enter {
                    if st.t9_selected < st.t9_matches.len() {
                        text_to_insert = Some(st.t9_matches[st.t9_selected].clone());
                    }
                    st.t9_active = false;
                    t9_box_k_clone.set_visible(false);
                    handled = true;
                }
            } else {
                if keyval == Key::Up {
                    if st.history_idx > 0 {
                        st.history_idx -= 1;
                        text_to_insert = Some(st.history[st.history_idx].clone());
                    }
                    handled = true;
                } else if keyval == Key::Down {
                    if st.history_idx + 1 < st.history.len() {
                        st.history_idx += 1;
                        text_to_insert = Some(st.history[st.history_idx].clone());
                    } else if st.history_idx + 1 == st.history.len() {
                        st.history_idx += 1;
                        text_to_insert = Some("".to_string());
                    }
                    handled = true;
                }
            }
        }
        
        if handled {
            if let Some(txt) = text_to_insert {
                entry_clone.set_text(&txt);
                entry_clone.set_position(-1);
            }
            return glib::Propagation::Stop;
        }

        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) && modifier.contains(gtk::gdk::ModifierType::SHIFT_MASK) {
            if keyval == Key::C || keyval == Key::c {
                term_clone.copy_clipboard_format(vte4::Format::Text);
                return glib::Propagation::Stop;
            } else if keyval == Key::V || keyval == Key::v {
                term_clone.paste_clipboard();
                return glib::Propagation::Stop;
            }
        }

        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) && !modifier.contains(gtk::gdk::ModifierType::SHIFT_MASK) {
            if let Some(ch) = keyval.to_unicode() {
                let ch_upper = ch.to_ascii_uppercase();
                let ctrl_byte = match ch_upper {
                    '@' => Some(0), 'A'..='Z' => Some((ch_upper as u8) - b'A' + 1),
                    '[' => Some(27), '\\' => Some(28), ']' => Some(29),
                    '^' => Some(30), '_' => Some(31), _ => None,
                };
                if let Some(b) = ctrl_byte {
                    term_clone.feed_child(&[b]);
                    if ['C', 'X', 'Z', 'D', 'L'].contains(&ch_upper) { entry_clone.set_text(""); }
                    return glib::Propagation::Stop;
                }
            }
        }

        if keyval == Key::Return || keyval == Key::KP_Enter {
            let cmd = current_text.trim();
            if !cmd.is_empty() {
                if cmd.starts_with("glavo search ") {
                    let query = cmd.replace("glavo search ", "");
                    let url = format!("https://google.com/search?q={}", query.replace(" ", "+"));
                    std::process::Command::new("xdg-open").arg(&url).spawn().ok();
                } else if cmd.starts_with("glavo web ") {
                    let url = cmd.replace("glavo web ", "");
                    let final_url = if url.starts_with("http") { url } else { format!("https://{}", url) };
                    std::process::Command::new("xdg-open").arg(&final_url).spawn().ok();
                } else if cmd == "glavo weather" {
                    term_clone.feed_child(b"curl wttr.in\r");
                } else if cmd.starts_with("glavo bg ") {
                    let hex = cmd.replace("glavo bg ", "").trim().to_string();
                    let mut st = state_clone2.borrow_mut();
                    st.bg_color = hex; apply_css(&provider_clone, &st);
                } else if cmd.starts_with("glavo transpety ") || cmd.starts_with("glavo opacity ") {
                    let alpha_str = if cmd.starts_with("glavo transpety ") { cmd.replace("glavo transpety ", "") } else { cmd.replace("glavo opacity ", "") };
                    if let Ok(alpha) = alpha_str.trim().parse::<f64>() {
                        let mut st = state_clone2.borrow_mut();
                        st.bg_alpha = alpha; apply_css(&provider_clone, &st);
                    }
                } else if cmd.starts_with("glavo font ") {
                    if let Ok(size) = cmd.replace("glavo font ", "").trim().parse::<i32>() {
                        let mut st = state_clone2.borrow_mut();
                        st.font_size = size;
                        let new_font = gtk::pango::FontDescription::from_string(&format!("Fira Code, JetBrains Mono {}", size));
                        term_clone.set_font(Some(&new_font));
                    }
                } else if cmd.starts_with("glavo textcolor ") {
                    let hex = cmd.replace("glavo textcolor ", "").trim().to_string();
                    if hex.len() == 6 {
                        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255) as f32 / 255.0;
                        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255) as f32 / 255.0;
                        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255) as f32 / 255.0;
                        let glassy_text = gtk::gdk::RGBA::new(r, g, b, 0.95);
                        term_clone.set_color_foreground(&glassy_text);
                    }
                } else if cmd == "glavo reset" {
                    let mut st = state_clone2.borrow_mut();
                    st.bg_color = "000000".to_string();
                    st.bg_alpha = 0.75;
                    st.font_size = 14;
                    apply_css(&provider_clone, &st);
                    let new_font = gtk::pango::FontDescription::from_string(&format!("Fira Code, JetBrains Mono {}", st.font_size));
                    term_clone.set_font(Some(&new_font));
                    let glassy_text = gtk::gdk::RGBA::new(0.95, 0.95, 0.95, 0.95);
                    term_clone.set_color_foreground(&glassy_text);
                } else if cmd == "glavo pax" {
                    let msg = "echo '\n[Easter Egg] Pax Historia — это отдельная сайт-игра!'\r";
                    term_clone.feed_child(msg.as_bytes());
                } else if cmd == "glavo kugoo" {
                    let msg = "echo '\n[Engineering Menu] Третий пункт-диаметр колеса. Пункт 9: настройка zero-start.'\r";
                    term_clone.feed_child(msg.as_bytes());
                } else {
                    term_clone.feed_child(format!("{}\r", current_text).as_bytes());
                }
                
                let mut st = state_clone2.borrow_mut();
                st.history.push(cmd.to_string());
                st.history_idx = st.history.len();
            } else {
                term_clone.feed_child(b"\r");
            }
            
            entry_clone.set_text("");
            t9_box_k_clone.set_visible(false);
            {
                let mut st = state_clone2.borrow_mut();
                st.t9_active = false;
            }
            return glib::Propagation::Stop;
        }
        
        glib::Propagation::Proceed
    });
    
    entry.add_controller(key_controller);

    let global_keys = gtk::EventControllerKey::new();
    let entry_focus_clone = entry.clone();
    let term_focus_clone = terminal.clone();
    
    global_keys.connect_key_pressed(move |_, keyval, _, modifier| {
        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) && keyval == Key::space {
            if entry_focus_clone.has_focus() {
                term_focus_clone.grab_focus();
            } else {
                entry_focus_clone.grab_focus();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(global_keys);

    let intercept_controller = gtk::EventControllerKey::new();
    intercept_controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    let entry_intercept = entry.clone();
    let term_intercept = terminal.clone();
    intercept_controller.connect_key_pressed(move |_, keyval, _, modifier| {
        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) && modifier.contains(gtk::gdk::ModifierType::SHIFT_MASK) {
            if keyval == Key::C || keyval == Key::c {
                term_intercept.copy_clipboard_format(vte4::Format::Text);
                return glib::Propagation::Stop;
            } else if keyval == Key::V || keyval == Key::v {
                term_intercept.paste_clipboard();
                return glib::Propagation::Stop;
            }
        }

        if !modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) && !modifier.contains(gtk::gdk::ModifierType::ALT_MASK) {
            if let Some(c) = keyval.to_unicode() {
                if !c.is_control() {
                    entry_intercept.grab_focus();
                    let mut text = entry_intercept.text().to_string();
                    text.push(c);
                    entry_intercept.set_text(&text);
                    entry_intercept.set_position(-1);
                    return glib::Propagation::Stop;
                }
            }
            if keyval == Key::BackSpace {
                entry_intercept.grab_focus();
                return glib::Propagation::Stop;
            }
        }
        glib::Propagation::Proceed
    });
    terminal.add_controller(intercept_controller);

    let scroll_controller = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    scroll_controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    
    let state_scroll = app_state.clone();
    let term_scroll = terminal.clone();
    
    scroll_controller.connect_scroll(move |controller, _dx, dy| {
        let modifiers = controller.current_event_state();
        if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
            let mut st = state_scroll.borrow_mut();
            if dy < 0.0 { st.font_size += 1; } else if dy > 0.0 { st.font_size -= 1; }
            if st.font_size < 6 { st.font_size = 6; }
            if st.font_size > 40 { st.font_size = 40; }
            
            let new_font = gtk::pango::FontDescription::from_string(&format!("Fira Code, JetBrains Mono {}", st.font_size));
            term_scroll.set_font(Some(&new_font));
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(scroll_controller);

    entry.grab_focus();
    window.present();
}
