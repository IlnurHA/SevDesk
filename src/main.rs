extern crate core;

mod command_handler;
mod data_manager;
mod fs_lib;
mod logic;
mod model;
mod regchange;
mod shortcuts;
mod tools;

use crate::data_manager::{
    create_base_dir, create_binds_data_file, create_common_desktops_dir,
    create_specific_desktops_data_file, is_base_data_file_exist, is_binds_data_file_exist,
    is_common_desktops_dir_exist, is_specific_data_file_exist, load_info, read_base,
    write_base_data_file,
};
// use crate::shortcuts;
use crate::logic::get_current_desktop;
use crate::shortcuts::{AppManager, KeyBoardState};
use std::path::PathBuf;
use std::{env, io};

// to handle console commands
fn read_line() -> String {
    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("Could not read line");
    buffer.trim().to_string()
}

fn get_env_arguments() -> Option<String> {
    let mut arguments = env::args();
    arguments.next()?;
    let args = arguments.collect::<Vec<String>>().join(" ");

    (!args.is_empty()).then_some(args)
}

// TODO:
//      convenient command creation
//      restrictions for name of desktops (?)
fn main() {
    let mut base_path;

    if !is_base_data_file_exist() {
        loop {
            println!("Enter base path for desktop storage:");
            base_path = read_line();

            if !PathBuf::from(&base_path).is_dir() {
                println!("This dir doesn't exist. Do you want to create it? Y/N");
                let answer = read_line();
                if answer.to_uppercase() == "Y" {
                    // create base dir
                    create_base_dir(&PathBuf::from(&base_path))
                        .expect("Cannot create base directory");
                    break;
                }
            } else {
                break;
            }
        }
        write_base_data_file(&base_path).expect("Cannot write base path to file");
    } else {
        base_path = read_base().expect("Cannot read base file");
    }

    let path_buf = PathBuf::from(&base_path);

    if !is_common_desktops_dir_exist(path_buf.as_path()) {
        create_common_desktops_dir(path_buf.as_path()).expect("Cannot create common desktops dir");
    }

    if !is_specific_data_file_exist(path_buf.as_path()) {
        create_specific_desktops_data_file(path_buf.as_path()).expect("Cannot create file");
    }

    if !is_binds_data_file_exist(path_buf.as_path()) {
        create_binds_data_file(path_buf.as_path()).expect("Cannot create file");
    }

    let (binds, specific_desktops) = load_info(path_buf.as_path()).expect("Cannot load info");

    println!("System loaded!");
    let mut command_handler =
        command_handler::CommandHandler::new(path_buf, binds, specific_desktops);

    let (desk_name, desk_path) = get_current_desktop().expect("Cannot read current desktop");
    if !(command_handler.existence_of_desktop_with_name_of(&desk_name)
        || command_handler.existence_of_specific_desktop_with_path(desk_path.as_path()))
    {
        loop {
            println!(
                "Current desktop is not available for this program. Do you want to add it? (Y/N)"
            );
            let answer = read_line();
            if answer.to_uppercase() == "Y" {
                println!("Please enter name for this desktop (it should be one word)");

                let mut desk_name = read_line();
                while command_handler
                    .parse_command(format!(
                        "create_specific_desk {} {}",
                        desk_name,
                        desk_path.display()
                    ))
                    .is_err()
                {
                    println!("Please enter another name");
                    desk_name = read_line();
                }
                break;
            } else if answer.to_uppercase() == "N" {
                break;
            }
        }
    }

    let mut app_manager: AppManager = shortcuts::AppManager::new();

    app_manager.process_parameters(get_env_arguments(), &mut command_handler);
    app_manager.start_program(&mut command_handler, KeyBoardState::new());
}
