use std::collections::{hash_map::Entry, HashMap};

use crate::{
    db::Database,
    fusion::{inventory_fingerprint, Device, DeviceFilterParser},
};

struct Table {
    aliases: Vec<String>,
    hosts: Vec<String>,
    models: Vec<String>,
    priorities: Vec<String>,
}

impl Table {
    fn new() -> Self {
        Self {
            aliases: vec!["ALIAS".to_string()],
            hosts: vec!["HOST".to_string()],
            models: vec!["MODEL".to_string()],
            priorities: vec!["PRIORITIES".to_string()],
        }
    }

    fn push(&mut self, row: &Device) {
        self.aliases
            .push(row.alias().unwrap_or_default().to_string());
        self.hosts.push(row.host().to_string());
        self.models
            .push(row.model().unwrap_or_default().to_string());
        self.priorities.push(
            row.priorities()
                .into_iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(","),
        );
    }

    pub fn pretty_print(self) {
        let Self {
            aliases,
            hosts,
            models,
            priorities,
        } = self;

        let alias_width = 1 + aliases.iter().map(|s| s.len()).max().unwrap();
        let model_width = 1 + models.iter().map(|s| s.len()).max().unwrap();
        let priority_width = 1 + priorities.iter().map(|s| s.len()).max().unwrap();

        for (((priority, alias), model), host) in priorities
            .into_iter()
            .zip(aliases.into_iter())
            .zip(models.into_iter())
            .zip(hosts.into_iter())
        {
            println!("{priority:priority_width$} {alias:alias_width$} {model:model_width$} {host}");
        }
    }
}

/// A device as printed by `--format=jsonl`.
///
/// This is part of the user interface;
/// other programs may read these fields by name.
#[derive(serde::Serialize)]
struct Record {
    alias: Option<String>,
    host: String,
    http_port: Option<u16>,
    https_port: Option<u16>,
    ssh_port: Option<u16>,
    https_self_signed: bool,
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<String>,
}

impl Record {
    fn new(device: &Device, with_credentials: bool) -> Self {
        let (username, password) = match with_credentials {
            true => (device.username(), device.password()),
            false => (None, None),
        };
        Self {
            alias: device.alias().map(String::from),
            host: device.host().to_string(),
            http_port: device.http_port().flatten(),
            https_port: device.https_port().flatten(),
            ssh_port: device.ssh_port(),
            https_self_signed: device.https_self_signed(),
            model: device.model().map(String::from),
            username,
            password,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, clap::ValueEnum)]
enum Format {
    /// A human readable table.
    #[default]
    Table,
    /// One JSON object per device and line.
    Jsonl,
}

#[derive(Clone, Debug, clap::Parser)]
pub struct ListCommand {
    /// How to print the devices.
    #[arg(long, value_enum, default_value_t)]
    format: Format,
    /// Include the username and password in JSONL output.
    #[arg(long)]
    with_credentials: bool,
    #[command(flatten)]
    device_filter: DeviceFilterParser,
}

impl ListCommand {
    pub async fn exec(self, db: &Database) -> anyhow::Result<()> {
        let Self {
            format,
            with_credentials,
            device_filter,
        } = self;
        let device_filter = device_filter.into_filter()?;

        let mut devices: HashMap<String, Device> = HashMap::new();

        for (a, d) in db.read_devices()? {
            let f = inventory_fingerprint(&d);
            match devices.entry(f) {
                Entry::Occupied(mut e) => {
                    e.get_mut().replace_inventory_device(a, d);
                }
                Entry::Vacant(e) => {
                    e.insert(Device::from_inventory_device(a, d));
                }
            };
        }

        let mut devices = devices
            .into_values()
            .filter(|d| d.is_matched_by(&device_filter))
            .collect::<Vec<_>>();
        devices.sort_by(Device::cmp);

        match format {
            Format::Table => {
                let mut table = Table::new();
                for device in &devices {
                    table.push(device);
                }
                table.pretty_print();
            }
            Format::Jsonl => {
                for device in &devices {
                    let record = serde_json::to_string(&Record::new(device, with_credentials))?;
                    println!("{record}");
                }
            }
        }

        Ok(())
    }
}
