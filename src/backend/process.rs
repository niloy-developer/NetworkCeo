use std::process::Command;

pub fn list (active: bool, fields: Option<String>) -> String{
    let mut cmd = Command::new("nmcli");
    if let Some(f) = fields{
        cmd.args(["-f", &f]);
    }

    cmd.args(["connection", "show"]);
    
    if active {
        cmd.arg("--active");
    }

    let output = cmd.output().expect("Error in the Kernal process");

    if output.status.success(){
        return String::from_utf8_lossy(&output.stdout).into_owned();
    } else {
        return String::from_utf8_lossy(&output.stderr).into_owned();
    }

}

pub fn of_connection (id: &str, i:bool)-> String {
    let mut cmd = Command::new("nmcli");

    if i {
    cmd.args(["connection", "up", id]);
    } else {
    cmd.args(["connection", "down", id]);
    }

    let output = cmd.output().expect("Error in kernal process");

    if output.status.success(){
        return String::from_utf8_lossy(&output.stdout).into_owned();
    } else {
        return String::from_utf8_lossy(&output.stderr).into_owned();
    }
}