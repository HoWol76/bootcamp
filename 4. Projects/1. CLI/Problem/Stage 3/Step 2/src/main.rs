use std::rc::Rc;

mod models;

mod db;
use db::*;

mod ui;

mod io_utils;
use io_utils::*;

mod navigator;
use navigator::*;

fn main() {
    // create database and navigator
    let db = Rc::new(JiraDatabase::new(String::from("data/db.json")));
    let mut nav = Navigator::new(db);

    loop {
        clearscreen::clear().unwrap();

        //implement the following functionality:
        // 1. get current page from navigator. If there is no current page exit the loop.
        let page = match nav.get_current_page() {
            Some(page) => page,
            None => break,
        };

        // 2. render page
        if let Err(error) = page.draw_page() {
            println!("Error rendering page: {}\nPress any key to continue", error);
            wait_for_key_press();
        }

        // 3. get user input
        let input = get_user_input();
        // println!("Got input |{}|", input);

        // 4. pass input to page's input handler
        let action = page.handle_input(&input.trim());
        // println!("Page wants action {:?}", action);
        // wait_for_key_press();

        // 5. if the page's input handler returns an action let the navigator process the action
        match action {
            Err(error) => {
                println!("Error handing input: {}\nPress any key to continue", error);
                wait_for_key_press();
            }
            Ok(Some(action)) => {
                if let Err(error) = nav.handle_action(action) {
                    println!(
                        "Error handling the action: {}\nPress any key to continue.",
                        error
                    );
                    wait_for_key_press();
                }
            }
            _ => {}
        }
    }
}
