// Inputs are canonical URLs from WebKit or WebView2, never browser-supplied commands.
pub const HOSTS: &[&str] = &[
    "ads.soundcloud.com","promoted.soundcloud.com","adswizz.com","doubleclick.net",
    "googlesyndication.com","googleadservices.com","googletagservices.com",
    "soundcloud-pax.pandora.com","soundcloud.pandora.com","adsrvr.org",
    "adnxs.com","amazon-adsystem.com","google-analytics.com","scorecardresearch.com",
];
pub const PATHS: &[(&str,&str)] = &[
    ("soundcloud.com","/audio-ad"), ("api-v2.soundcloud.com","/ads/"),
    ("api-v2.soundcloud.com","/promoted"), ("api.soundcloud.com","/promoted"),
    ("p-cdn.us","/public/"), ("sndcdn.com","/audio/"),
];
pub fn domain(host:&str, suffix:&str)->bool {
    host==suffix || host.strip_suffix(suffix).is_some_and(|s|s.ends_with('.'))
}
#[cfg(any(windows, test))]
pub fn blocked(host:&str,path:&str)->bool{
    HOSTS.iter().any(|d|domain(host,d)) ||
    PATHS.iter().any(|(d,p)|domain(host,d) && path.starts_with(p))
}
pub fn trusted(host:&str)->bool{
    domain(host,"soundcloud.com") || matches!(host,"accounts.google.com"|"appleid.apple.com"|"www.facebook.com"|"m.facebook.com")
}
#[test]
fn filters(){
    for (h,p) in [("api-v2.soundcloud.com","/audio-ads?x=1"),("a.adswizz.com","/"),
      ("cont-1.p-cdn.us","/public/x"),("a.sndcdn.com","/audio/a.mp3"),("ads.soundcloud.com","/")] {
        assert!(blocked(h,p));
    }
    for (h,p) in [("cf-hls-media.sndcdn.com","/media/123"),("api-v2.soundcloud.com","/tracks/42"),
      ("soundcloud.com","/artist/ads"),("accounts.google.com","/"),("fakedoubleclick.net","/")]{
        assert!(!blocked(h,p));
    }
    assert!(!trusted("soundcloud.com.fake.org"));
    assert!(trusted("secure.soundcloud.com"));
}
