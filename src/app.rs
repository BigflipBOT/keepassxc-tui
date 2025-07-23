#![allow(dead_code)]
use std::io::Write;
use std::process::{Command, Stdio};
use url::{Url, ParseError};

#[derive(Debug)]
enum Focus {
    Selection,
    Edit,
    Search,
}

#[derive(Debug)]
struct Entry {
    // group: ,
    title: String,
    user_name: String,
    password: String,
    url: Url,
    notes: String,    
}
