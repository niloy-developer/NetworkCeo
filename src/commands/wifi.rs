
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

pub fn scan_wf() {
    general(&["device", "wifi", "rescan"]);
}

pub fn connect_wf(id:String, pass: String) {
    general(&["device", "wifi", "connect", &id, &pass]);
}

pub fn show_password_wf(){
    general(&["device", "wifi", "show-password"]);
}

pub fn hotspot_wf(name: String, pass: String) {
    general(&["-s", "device", "wifi", "hotspot", &name, &pass]);
}