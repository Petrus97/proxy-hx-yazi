use zellij_tile::prelude::*;

use std::{collections::BTreeMap, env::current_dir, path::PathBuf, thread::sleep, time::Duration};

struct State {
    // the state of the plugin
    helix_pane_id: Option<u32>,
    yazi_pane_id: Option<u32>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            helix_pane_id: Default::default(),
            yazi_pane_id: Default::default(),
        }
    }
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        // set_selectable(false); // can't be selected by the user
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::OpenTerminalsOrPlugins,
            PermissionType::WriteToStdin,
            PermissionType::ReadCliPipes,
        ]);
        subscribe(&[
            EventType::TabUpdate,
            EventType::PaneUpdate,
            EventType::PermissionRequestResult,
        ]);
        eprintln!("Bridge Plugin Loaded!");
    }

    // On PaneUpdate Event save the panes where Helix or Yazi are started in
    // If already saved, ignore the event
    fn update(&mut self, event: Event) -> bool {
        let should_render = false;
        match event {
            Event::PaneUpdate(pane_manifest) => {
                // eprintln!("Received PaneUpdate event!");
                if self.helix_pane_id.is_none() || self.yazi_pane_id.is_none() {
                    for (_, panes) in pane_manifest.panes {
                        for pane in panes {
                            if pane.is_plugin {
                                continue;
                            }
                            // Match by terminal command or pane title
                            if pane.title.contains("hx") || pane.title.contains("helix") {
                                self.helix_pane_id = Some(pane.id);
                            }
                            if pane.title.contains("yazi") {
                                self.yazi_pane_id = Some(pane.id);
                            }
                            if pane.terminal_command.is_some() {
                                let cmd = pane.terminal_command.unwrap();
                                if cmd.contains("hx") {
                                    self.helix_pane_id = Some(pane.id);
                                } else if cmd.contains("yazi") {
                                    self.yazi_pane_id = Some(pane.id);
                                    eprintln!("Yazi cmd: {}", cmd);
                                } else {
                                    continue;
                                }
                            }
                        }
                    }
                } else {
                    // println!(
                    //     "Helix Pane ID: {} Yazi Pane ID: {}",
                    //     self.helix_pane_id.unwrap_or(0xFFFFFFFF),
                    //     self.yazi_pane_id.unwrap_or(0xFFFFFFFF)
                    // );
                }
            }
            Event::PermissionRequestResult(status) => {
                eprintln!("Permission Granted? {:?}", status);
            }
            Event::TabUpdate(_tabs_info) => {}
            _ => {}
        }
        should_render
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        eprintln!("PIPE RECEIVED!");
        if pipe_message.name == "proxy" {
            if let Some(payload) = pipe_message.payload {
                if payload.starts_with("reveal:") {
                    eprintln!("{}", payload);
                    if let Some(yazi_id) = self.yazi_pane_id {
                        let path = payload.trim_start_matches("reveal:").to_string();

                        let pane_id = PaneId::Terminal(yazi_id);

                        // "g" + Space is the Change directory dialog in Yazi
                        write_chars_to_pane_id("g ", pane_id);
                        // FIXME: This is the only workaroud I found to wait the dialog appearing
                        // need to check if the number still makes sense when the system is under workload.
                        // Can it be an argument for the plugin?
                        sleep(Duration::from_millis(200));
                        write_chars_to_pane_id(path.as_str(), pane_id);
                        // Send the enter key
                        write_to_pane_id(vec![0x0D], pane_id);

                        focus_pane_with_id(pane_id, false, false);
                    }
                } else if payload.starts_with("open:") {
                    if let Some(helix_id) = self.helix_pane_id {
                        let files = payload.trim_start_matches("open:");
                        let pane_id = PaneId::Terminal(helix_id);
                        // Send Esc command
                        write_to_pane_id(vec![0x1B], pane_id);
                        let opener = format!(":open {}", files);
                        write_chars_to_pane_id(opener.as_str(), pane_id);
                        // Send the Enter
                        write_to_pane_id(vec![0x0D], pane_id);

                        focus_pane_with_id(pane_id, false, false);
                    }
                } else {
                    eprintln!("Unknown: {}", payload);
                }
            }
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}
