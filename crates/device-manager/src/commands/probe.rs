use rs4a_vapix::apis::basic_device_info_1::{
    AllProperties, Architecture, GetAllPropertiesRequest, RestrictedProperties,
    UnrestrictedProperties,
};

use crate::Netloc;

/// The properties printed by default.
///
/// Names match those of the corresponding VAPIX properties,
/// so that the output is consistent with `--all`.
#[derive(serde::Serialize)]
#[serde(rename_all = "PascalCase")]
struct CommonProperties {
    serial_number: String,
    prod_nbr: String,
    prod_type: String,
    version: String,
    architecture: Architecture,
    soc: String,
}

impl From<AllProperties> for CommonProperties {
    fn from(value: AllProperties) -> Self {
        let AllProperties {
            unrestricted:
                UnrestrictedProperties {
                    serial_number,
                    prod_nbr,
                    prod_type,
                    version,
                    ..
                },
            restricted: RestrictedProperties {
                architecture, soc, ..
            },
        } = value;
        Self {
            serial_number,
            prod_nbr,
            prod_type,
            version,
            architecture,
            soc,
        }
    }
}

#[derive(Clone, Debug, clap::Args)]
pub struct ProbeCommand {
    #[command(flatten)]
    pub netloc: Netloc,
    /// Print all properties instead of only the most commonly useful ones.
    #[arg(long)]
    pub all: bool,
}

impl ProbeCommand {
    pub async fn exec(self) -> anyhow::Result<String> {
        let Self { netloc, all } = self;
        let client = netloc.connect().await?;

        let properties = GetAllPropertiesRequest::new()
            .send(&client)
            .await?
            .property_list;
        let json = match all {
            true => serde_json::to_string(&properties)?,
            false => serde_json::to_string(&CommonProperties::from(properties))?,
        };
        Ok(format!("{json}\n"))
    }
}
