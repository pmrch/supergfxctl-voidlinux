use crate::error::GfxError;
use log::info;
use std::process::Command;

#[derive(Debug, Copy, Clone)]
pub enum RunitServiceAction {
    Stop,
    Start,
    Restart,
}

impl From<RunitServiceAction> for &str {
    fn from(s: RunitServiceAction) -> Self {
        match s {
            RunitServiceAction::Stop => "stop",
            RunitServiceAction::Start => "start",
            RunitServiceAction::Restart => "restart",
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum RunitServiceState {
    Active,
    Inactive,
}

impl From<RunitServiceState> for &str {
    fn from(s: RunitServiceState) -> Self {
        match s {
            RunitServiceState::Active => "run:",
            RunitServiceState::Inactive => "down:",
        }
    }
}

pub fn do_runit_service_action(action: RunitServiceAction, service: &str) -> Result<(), GfxError> {
    let mut cmd = Command::new("sv");
    cmd.arg(<&str>::from(action));
    cmd.arg(service);

    info!("Running sv command {action:?} on {service}");
    let status = cmd.status().map_err(|err| GfxError::Command(format!("{cmd:?}"), err))?;
    if !status.success() {
        let msg = format!("sv {action:?} {service} failed: {status:?}",);
        return Err(GfxError::RunitServiceAction(msg));
    }

    Ok(())
}

/// Get systemd unit state. Blocks while command is run.
pub fn is_runit_service_state(state: RunitServiceState, service: &str) -> Result<bool, GfxError> {
    let mut cmd = Command::new("sv");
    cmd.arg("status");
    cmd.arg(service);

    let output = cmd.output().map_err(|err| GfxError::Command(format!("{:?}", cmd), err))?;
    if !output.status.success() {
        return Ok(false);
    }

    if output.stdout.starts_with(<&str>::from(state).as_bytes()) {
        return Ok(true);
    }

    Ok(false)
}

/// Wait for a systemd unit to change to `state`. Checks state every 250ms for 3 seconds. Blocks while running wait.
pub fn wait_runit_service_state(state: RunitServiceState, unit: &str) -> Result<(), GfxError> {
    let mut cmd = Command::new("sv");
    cmd.arg("status");
    cmd.arg(unit);

    let mut count = 0;

    while count <= (4 * 3) {
        // 3 seconds max
        let output = cmd.output().map_err(|err| GfxError::Command(format!("{:?}", cmd), err))?;
        if output.stdout.starts_with(<&str>::from(state).as_bytes()) {
            return Ok(());
        }

        // fine to block here, nobody doing shit now
        std::thread::sleep(std::time::Duration::from_millis(250));
        count += 1;
    }
    Err(GfxError::SystemdUnitWaitTimeout(<&str>::from(state).into()))
}
