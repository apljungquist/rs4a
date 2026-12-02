use std::{borrow::Cow, cmp::Ordering};

use url::Host;

pub struct Device {
    inventory_device: Option<(String, crate::db::Device)>,
}

impl Device {
    pub fn cmp(lhs: &Self, other: &Self) -> Ordering {
        lhs.priority()
            .cmp(&other.priority())
            .then_with(|| lhs.host().cmp(&other.host()))
            .then_with(|| lhs.http_port().cmp(&other.http_port()))
    }

    pub fn from_inventory_device(alias: String, device: crate::db::Device) -> Self {
        Self {
            inventory_device: Some((alias, device)),
        }
    }

    pub fn replace_inventory_device(
        &mut self,
        alias: String,
        device: crate::db::Device,
    ) -> Option<(String, crate::db::Device)> {
        self.inventory_device.replace((alias, device))
    }

    pub(crate) fn alias(&self) -> Option<Cow<str>> {
        if let Some((a, _)) = self.inventory_device.as_ref() {
            return Some(a.into());
        }
        None
    }

    pub(crate) fn host(&self) -> Host {
        if let Some((_, d)) = self.inventory_device.as_ref() {
            return d.host.clone();
        }
        unreachable!()
    }

    /// Returns any port mapping for the HTTP port.
    ///
    /// This is how the values should be interpreted:
    ///
    /// - `None`: Not known, because the device is not accessible or should not be accessed.
    /// - `Some(None)`: No port remapping.
    /// - `Some(Some(p))`: The port has been remapped to `p`
    pub fn http_port(&self) -> Option<Option<u16>> {
        let mut values = Vec::new();
        values.extend(self.inventory_device.as_ref().map(|(_, d)| d.http_port));
        values.dedup();
        debug_assert!(values.len() < 2);
        values.pop()
    }

    /// Returns any port mapping for the HTTPS port.
    ///
    /// This is how the values should be interpreted:
    ///
    /// - `None`: Not known, because the device is not accessible or should not be accessed.
    /// - `Some(None)`: No port remapping.
    /// - `Some(Some(p))`: The port has been remapped to `p`
    pub fn https_port(&self) -> Option<Option<u16>> {
        let mut values = Vec::new();
        values.extend(self.inventory_device.as_ref().map(|(_, d)| d.https_port));
        values.dedup();
        debug_assert!(values.len() < 2);
        values.pop()
    }

    pub fn username(&self) -> Option<String> {
        let mut values = Vec::new();
        values.extend(
            self.inventory_device
                .as_ref()
                .map(|(_, d)| d.username.clone()),
        );
        values.dedup();
        debug_assert!(values.len() < 2);
        values.pop()
    }

    pub fn password(&self) -> Option<String> {
        let mut values = Vec::new();
        // TODO: Consider propagating the password type or removing it altogether.
        values.extend(
            self.inventory_device
                .as_ref()
                .map(|(_, d)| d.password.dangerous_reveal().to_string()),
        );
        values.dedup();
        debug_assert!(values.len() < 2);
        values.pop()
    }

    pub(crate) fn model(&self) -> Option<Cow<str>> {
        if let Some((_, d)) = self.inventory_device.as_ref() {
            return d.model.as_deref().map(Cow::from);
        }
        None
    }

    pub fn priorities(&self) -> Vec<u8> {
        let mut priorities = Vec::new();
        if self.inventory_device.is_some() {
            priorities.push(1)
        }
        priorities
    }

    fn priority(&self) -> u8 {
        self.priorities()
            .into_iter()
            .min()
            .expect("Constructors ensure at least one source is set")
    }

    pub(crate) fn ssh_port(&self) -> Option<u16> {
        if let Some((_, d)) = self.inventory_device.as_ref() {
            return d.ssh_port;
        }
        None
    }

    pub(crate) fn https_self_signed(&self) -> bool {
        if let Some((_, d)) = self.inventory_device.as_ref() {
            return d.https_self_signed;
        }
        unreachable!()
    }

    pub fn is_matched_by(&self, device_filter: &DeviceFilter) -> bool {
        device_filter.matches(BorrowedDevice {
            alias: self.alias(),
            model: self.model(),
        })
    }
}

impl Device {}

// TODO: Consider making these mandatory.
pub struct BorrowedDevice<'a> {
    pub(crate) alias: Option<Cow<'a, str>>,
    pub(crate) model: Option<Cow<'a, str>>,
}

#[derive(Clone, Debug, clap::Parser)]
pub struct DeviceFilterParser {
    /// Consider only devices with a matching alias.
    ///
    /// Accepts a glob pattern.
    #[arg(long)]
    alias: Option<String>,
    /// Consider only devices with a matching model.
    ///
    /// Accepts a glob pattern.
    #[arg(long, short)]
    model: Option<String>,
}

impl DeviceFilterParser {
    pub fn into_filter(self) -> anyhow::Result<DeviceFilter> {
        let Self { alias, model } = self;
        let alias = alias
            .map(|s| glob::Pattern::new(s.to_lowercase().as_str()))
            .transpose()?;
        let model = model
            .map(|s| glob::Pattern::new(s.to_lowercase().as_str()))
            .transpose()?;
        Ok(DeviceFilter { alias, model })
    }
}

pub struct DeviceFilter {
    alias: Option<glob::Pattern>,
    model: Option<glob::Pattern>,
}

impl DeviceFilter {
    pub fn matches(&self, d: BorrowedDevice) -> bool {
        let BorrowedDevice { alias, model } = d;

        if let Some(p) = self.alias.as_ref() {
            if let Some(alias) = alias {
                if !p.matches(&alias.to_lowercase()) {
                    return false;
                }
            } else {
                return false;
            }
        }

        if let Some(p) = self.model.as_ref() {
            if let Some(model) = model {
                if !p.matches(&model.to_lowercase()) {
                    return false;
                }
            } else {
                return false;
            }
        }

        true
    }
}

pub fn inventory_fingerprint(d: &crate::db::Device) -> String {
    format!("{}:{}", d.host, d.http_port.unwrap_or(80))
}
