use crate::model::{ParseError, PasswdEntry};

pub fn parse_passwd_line (input: &str) -> Result<PasswdEntry, ParseError> {
    let fields: Vec<&str> = input.split(':').collect();

    if fields.len() != 7 {
        return Err(ParseError::InvalidFieldCount);
    }

    if fields[0].is_empty() {
        return Err(ParseError::EmptyUsername);
    }
    
    let uid = match fields[2].parse::<u32>() {
        Ok(value) => value,
        Err(_) => return Err(ParseError::InvalidUid),        
    };

    let gid = match fields[3].parse::<u32>() {
        Ok(value) => value,
        Err(_) => return Err(ParseError::InvalidGid),
    };

    Ok(PasswdEntry { 
        username: fields[0].to_string(), 
        uid, 
        gid, 
        home: fields[5].to_string(), 
        shell: fields[6].to_string(), 
    })
}

#[cfg(test)]
mod tests {

use super::parse_passwd_line;

    #[test]
    fn parses_valid_passwd_line() {
        let input = "root:x:0:0:root:/root:/bin/bash";

        let entry = match parse_passwd_line(input) {
            Ok(entry) => entry,
            Err(_) => panic!("expected a valid passwd line"),
        };

        assert_eq!(entry.username, "root");
        assert_eq!(entry.uid, 0);
        assert_eq!(entry.gid, 0);
        assert_eq!(entry.home, "/root");
        assert_eq!(entry.shell, "/bin/bash")
    }
}