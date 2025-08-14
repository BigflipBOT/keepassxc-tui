#![allow(dead_code, unused_imports)]
use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};
use url::{Url, ParseError};

#[derive(Debug)]
enum Focus {
    Selection,
    Edit,
    Search,
}

#[derive(Debug)]
struct Entry {
    // group
    title: String,
    user_name: String,
    password: String,
    url: Url,
    notes: String,    
    // totp:
    // icon:
    // lastmodified:
    // created:
}

#[derive(Debug)]
struct Group {
    // name: String,
    entries: Vec<Entry>,
    subgroups: RefCell<Vec<Rc<Group>>>,
    parent: RefCell<Weak<Group>>,
}

#[derive(Debug)]
pub struct Database {
    root: Group,
}

impl Database {
    pub fn open(path: String, password: Option<String>, keyfile: Option<String>){
        let mut handler = Command::new("keepassxc-cli");
        handler
            .arg("export")
            .arg("-q")
            .arg("-f")
            .arg("csv")
            .arg(path)
            .stdin(Stdio::piped());
            // .stdout(Stdio::piped());

        if keyfile.is_some() {
            handler
                .arg("-k")
                .arg(keyfile.unwrap());
        }

        let mut child = handler
            .spawn()
            .expect("keepassxc-cli command failed to run");

        let mut stdin = child.stdin.take().expect("Failed to open stdin");

        let password_string = password.unwrap().clone() + "\n";
        std::thread::spawn(move || {
            stdin.write_all(password_string.as_bytes()).expect("Failed to write to stdin");
        });

        let csv = child.wait_with_output().expect("Failed to read stdout");

        // debug print
        // print!("{}", String::from_utf8_lossy(&output.stdout));
    }
}
