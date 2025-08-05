pub struct BitrateProfile {
    pub name: &'static str,
    pub min_bandwidth: u32,
}

pub const BITRATE_PROFILES: &[BitrateProfile] = &[
    BitrateProfile { name: "1080p", min_bandwidth: 5000 },
    BitrateProfile { name: "720p",  min_bandwidth: 2500 },
    BitrateProfile { name: "480p",  min_bandwidth: 1000 },
    BitrateProfile { name: "360p",  min_bandwidth: 600 },
    BitrateProfile { name: "240p",  min_bandwidth: 300 },
];

pub fn select_bitrate(bandwidth_kbps: u32) -> &'static str {
    for profile in BITRATE_PROFILES {
        if bandwidth_kbps >= profile.min_bandwidth {
            return profile.name;
        }
    }
    BITRATE_PROFILES.last().unwrap().name
}
