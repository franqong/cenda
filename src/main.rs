//use std::collections::hash_map::Entry;

use crate::model::{Category, CheckResult, PasswdEntry, Status, ParseError}; //imports de los tipos
use crate::checks::passwd::parse_passwd_line;

mod model;
mod checks;

fn main() {
    //println!("Cenda: Security Auditor");

    let check_test = CheckResult{
        id: String::from("first_user_check"),
        category: Category::Users,
        status: Status::Pass,
        message: String::from("First User Check"),
        recommendation: None
    };

    let user_test = PasswdEntry{
        username: String::from("root"),
        uid: 0,
        gid: 0,
        home: String::from("/root"),
        shell: String::from("/bin/bash")
    };

    //let malformed_line = ":x:0:0:root:/root:/bin/bash";
    let valid_line = "root:x:0:0:root:/root:/bin/bash";

    match parse_passwd_line(valid_line) {
        Ok(entry) => {
            println!("The line is valid");
            println!("Username: {}", entry.username);
            println!("UID: {}", entry.uid);
        },
        Err(ParseError::InvalidFieldCount) => println!("Invalid field count"),
        Err(ParseError::EmptyUsername) => println!("Username is empty"),
        Err(ParseError::InvalidUid) => println!("UID is invalid"),
        Err(ParseError::InvalidGid) => println!("GID is invalid"),
    }

    println!("Check ID: {}", check_test.id);
    println!("User: {}", user_test.username);
    println!("UID: {}", user_test.uid);
    
}
