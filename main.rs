#![windows_subsystem = "windows"]
use std::thread;
use std::time::Duration;
use active_win_pos_rs::{get_active_window, ActiveWindow};
use chrono::Local;
use rusqlite::{Connection, Result};

fn get_win() -> Result<ActiveWindow, ()> {
    let active_window = get_active_window()?;
    Ok(active_window)
}

fn check_win(startapp: &str, win: &ActiveWindow) -> bool {
    if startapp != win.app_name {
        false
    } else {
        true
    }
}

fn main() {

    let db_connection = Connection::open("db.sqlite").unwrap();
    db_connection.execute("CREATE TABLE IF NOT EXISTS monitoring (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            window_title    TEXT NOT NULL,
            window_app_name TEXT NOT NULL,
            duration        TEXT NOT NULL,
            start_time      TEXT NOT NULL
        )",
                          []);
    loop {
        let my_window = match get_win() {
            Ok(win) => win,
            Err(_) => {
                thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        let win_title = my_window.title.clone();
        let starting_app = my_window.app_name.clone();
        let init_time = Local::now();
        let init_time_string = init_time.format("%Y-%m-%d %H:%M:%S").to_string();
        loop{
            thread::sleep(Duration::from_secs(1));
            match get_win() {
            Ok(current_win) => {
                if !check_win(&starting_app, &current_win) {
                    break;
                }
            }
            Err(_) => break,
        }}
        let final_time = Local::now();
        let duration = final_time.signed_duration_since(init_time);
        let total_seconds = duration.num_seconds();
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;
        let duration_string = format!("{:02}:{:02}:{:02}", hours, minutes, seconds);
        db_connection.execute("INSERT INTO monitoring (window_title, window_app_name, duration, start_time) VALUES (?, ?, ?, ?)", (
            &win_title,
            &starting_app,
            &duration_string,
            &init_time_string,
        )).unwrap();
    }
}