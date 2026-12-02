use crate::CoreError;

pub use crate::antidetect::{
    open_url_via_cdp, AntidetectLaunchInfo as MostLoginLaunchInfo,
    AntidetectProfileInfo as MostLoginProfileInfo, AntidetectProvider, DEFAULT_MOSTLOGIN_API_URL,
};

pub fn open_mostlogin_profile(
    api_url: Option<&str>,
    api_token: Option<&str>,
    profile_id: &str,
    url: Option<&str>,
) -> Result<MostLoginLaunchInfo, CoreError> {
    crate::antidetect::open_antidetect_profile(
        AntidetectProvider::MostLogin,
        api_url,
        api_token,
        profile_id,
        url,
    )
}

pub fn close_mostlogin_profile(
    api_url: Option<&str>,
    api_token: Option<&str>,
    profile_id: &str,
) -> Result<(), CoreError> {
    crate::antidetect::close_antidetect_profile(
        AntidetectProvider::MostLogin,
        api_url,
        api_token,
        profile_id,
    )
}

pub fn list_mostlogin_profiles(
    api_url: Option<&str>,
    api_token: Option<&str>,
) -> Result<Vec<MostLoginProfileInfo>, CoreError> {
    crate::antidetect::list_antidetect_profiles(
        AntidetectProvider::MostLogin,
        api_url,
        api_token,
    )
}
