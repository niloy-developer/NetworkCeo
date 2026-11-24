use std::process::Command;

fn general(args: &[&str]) {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");

    if output.status.success() {
        print!("{}", String::from_utf8_lossy(&output.stdout).into_owned());
    } else {
        eprint!("{}", String::from_utf8_lossy(&output.stderr).into_owned());
    }
}

pub fn list_vc () {
    general(&["-f", "NAME,TYPE,STATE", "connection", "show"]);
}