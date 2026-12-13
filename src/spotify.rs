use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};
use wox_plugin::{
    Context, DeleteCacheOption, HttpFetchOption, LogLevel, OpenUrlOption, ReadCacheOption,
    SetSettingOption, WoxApi, WriteCacheOption,
};

pub const CLIENT_ID_SETTING_KEY: &str = "clientId";
pub const ACCESS_TOKEN_SETTING_KEY: &str = "access_token";
pub const PKCE_CACHE_KEY: &str = "pkce_code_verifier";
pub const REDIRECT_URI: &str =
    "wox://plugin/aeb94d3d-9c39-4917-9cd0-a4cde95433a2?action=spotify-auth";

const SPOTIFY_AUTHORIZE_URL: &str = "https://accounts.spotify.com/authorize";
const SPOTIFY_TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const SPOTIFY_API_BASE: &str = "https://api.spotify.com/v1";

const SPOTIFY_SCOPE: &str = "user-modify-playback-state \
    user-read-playback-state \
    user-read-currently-playing \
    user-read-playback-position \
    user-read-recently-played \
    user-top-read \
    user-read-email \
    user-read-private \
    user-library-read \
    user-library-modify \
    playlist-read-private \
    playlist-read-collaborative \
    playlist-modify-public \
    playlist-modify-private \
    user-follow-read \
    user-follow-modify";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub refresh_token: String,
    pub expires: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ImageObject {
    pub url: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Device {
    pub id: Option<String>,
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DevicesResponse {
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SimplifiedArtist {
    pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Followers {
    pub total: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Artist {
    pub id: String,
    pub name: String,
    pub uri: String,
    pub images: Vec<ImageObject>,
    pub followers: Followers,
    pub popularity: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub uri: String,
    pub release_date: String,
    pub artists: Vec<SimplifiedArtist>,
    pub images: Vec<ImageObject>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub uri: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub duration_ms: i64,
    pub artists: Vec<SimplifiedArtist>,
    pub album: Album,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub uri: String,
    pub images: Vec<ImageObject>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CurrentlyPlayingResponse {
    pub is_playing: bool,
    pub progress_ms: Option<i64>,
    pub item: Option<Track>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct QueueResponse {
    pub queue: Vec<Track>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RecentPlayItem {
    pub track: Track,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RecentlyPlayedResponse {
    pub items: Vec<RecentPlayItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Paging<T> {
    pub items: Vec<T>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SearchResponse {
    pub playlists: Option<Paging<Option<Playlist>>>,
    pub artists: Option<Paging<Artist>>,
    pub tracks: Option<Paging<Track>>,
    pub albums: Option<Paging<Album>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub id: String,
    pub display_name: String,
    pub email: String,
    pub images: Vec<ImageObject>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FollowedArtistsResponse {
    pub artists: Paging<Artist>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SavedTrackItem {
    pub track: Track,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SavedAlbumItem {
    pub album: Album,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn base64url_encode_no_pad(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i] as u32;
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        }
        if i + 2 < bytes.len() {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

/// Pure-Rust SHA-256 for PKCE S256 code_challenge without external crypto crates.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn generate_code_verifier() -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::with_capacity(64);
    for _ in 0..8 {
        let mut v = RandomState::new().build_hasher().finish();
        for _ in 0..8 {
            out.push(CHARS[(v as usize) % CHARS.len()] as char);
            v >>= 8;
        }
    }
    out
}

pub fn build_authorize_url(client_id: &str, code_verifier: &str) -> String {
    let challenge = base64url_encode_no_pad(&sha256(code_verifier.as_bytes()));
    format!(
        "{SPOTIFY_AUTHORIZE_URL}?response_type=code&client_id={}&scope={}&code_challenge_method=S256&code_challenge={}&redirect_uri={}",
        url_encode(client_id),
        url_encode(SPOTIFY_SCOPE),
        url_encode(&challenge),
        url_encode(REDIRECT_URI),
    )
}

pub fn load_stored_token(ctx: &Context, api: &WoxApi) -> Option<AccessToken> {
    let raw = api.get_setting(ctx, ACCESS_TOKEN_SETTING_KEY);
    if raw.trim().is_empty() {
        return None;
    }
    serde_json::from_str::<AccessToken>(&raw)
        .ok()
        .filter(|t| !t.access_token.is_empty())
}

pub fn save_stored_token(ctx: &Context, api: &WoxApi, token: &AccessToken) {
    if let Ok(json) = serde_json::to_string(token) {
        let _ = api.set_setting(ctx, SetSettingOption::new(ACCESS_TOKEN_SETTING_KEY, json));
    }
}

pub fn clear_stored_token(ctx: &Context, api: &WoxApi) {
    let _ = api.set_setting(ctx, SetSettingOption::new(ACCESS_TOKEN_SETTING_KEY, ""));
}

pub fn start_auth(ctx: &Context, api: &WoxApi) {
    let client_id = api.get_setting(ctx, CLIENT_ID_SETTING_KEY).trim().to_string();
    if client_id.is_empty() {
        api.log(ctx, LogLevel::Error, "Spotify client ID is not configured");
        return;
    }
    let verifier = generate_code_verifier();
    let _ = api.write_cache(ctx, WriteCacheOption::new(PKCE_CACHE_KEY, &verifier));
    let url = build_authorize_url(&client_id, &verifier);
    let res = api.open_url(ctx, OpenUrlOption::new(url));
    if !res.success {
        api.log(
            ctx,
            LogLevel::Error,
            format!("Failed to open Spotify auth URL: {}", res.err_msg),
        );
    }
}

pub fn exchange_code_for_token(ctx: &Context, api: &WoxApi, code: &str) -> Result<AccessToken, String> {
    let client_id = api.get_setting(ctx, CLIENT_ID_SETTING_KEY).trim().to_string();
    if client_id.is_empty() {
        return Err("Spotify client ID is not configured".to_string());
    }
    let cache = api.read_cache(ctx, ReadCacheOption::new(PKCE_CACHE_KEY));
    let verifier = if cache.success && cache.found {
        cache.data
    } else {
        String::new()
    };
    let form = format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        url_encode(code),
        url_encode(REDIRECT_URI),
        url_encode(&client_id),
        url_encode(&verifier),
    );
    let resp = api.http_fetch(
        ctx,
        HttpFetchOption::new(SPOTIFY_TOKEN_URL)
            .method("POST")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .timeout_ms(15_000),
    );
    if !resp.success || !(200..300).contains(&resp.status_code) {
        return Err(format!(
            "Failed to exchange Spotify auth code (HTTP {}): {} {}",
            resp.status_code, resp.err_msg, resp.body
        ));
    }
    let mut token: AccessToken = serde_json::from_str(&resp.body)
        .map_err(|e| format!("Invalid Spotify token JSON: {e}"))?;
    token.expires = now_ms() + token.expires_in * 1000;
    save_stored_token(ctx, api, &token);
    let _ = api.delete_cache(ctx, DeleteCacheOption::new(PKCE_CACHE_KEY));
    Ok(token)
}

pub fn ensure_valid_token(ctx: &Context, api: &WoxApi) -> Option<String> {
    let mut token = load_stored_token(ctx, api)?;
    let now = now_ms();
    if token.expires - now > 5 * 60 * 1000 {
        return Some(token.access_token);
    }
    if token.refresh_token.is_empty() {
        return None;
    }
    let client_id = api.get_setting(ctx, CLIENT_ID_SETTING_KEY).trim().to_string();
    if client_id.is_empty() {
        return None;
    }
    let form = format!(
        "grant_type=refresh_token&refresh_token={}&client_id={}",
        url_encode(&token.refresh_token),
        url_encode(&client_id),
    );
    let resp = api.http_fetch(
        ctx,
        HttpFetchOption::new(SPOTIFY_TOKEN_URL)
            .method("POST")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .timeout_ms(15_000),
    );
    if !resp.success || !(200..300).contains(&resp.status_code) {
        api.log(
            ctx,
            LogLevel::Error,
            format!(
                "Failed to refresh Spotify access token (HTTP {}): {} {}",
                resp.status_code, resp.err_msg, resp.body
            ),
        );
        return if token.expires > now {
            Some(token.access_token)
        } else {
            None
        };
    }
    if let Ok(mut refreshed) = serde_json::from_str::<AccessToken>(&resp.body) {
        if refreshed.refresh_token.is_empty() {
            refreshed.refresh_token = token.refresh_token;
        }
        refreshed.expires = now_ms() + refreshed.expires_in * 1000;
        save_stored_token(ctx, api, &refreshed);
        token = refreshed;
        return Some(token.access_token);
    }
    None
}

fn api_request(
    ctx: &Context,
    api: &WoxApi,
    method: &str,
    path: &str,
    body: Option<String>,
) -> Result<(i32, String), String> {
    let token = ensure_valid_token(ctx, api)
        .ok_or_else(|| "Spotify authentication required".to_string())?;
    let mut opt = HttpFetchOption::new(format!("{SPOTIFY_API_BASE}{path}"))
        .method(method)
        .header("Authorization", format!("Bearer {token}"))
        .timeout_ms(10_000);
    if let Some(payload) = body {
        opt = opt
            .header("Content-Type", "application/json")
            .body(payload);
    }
    let resp = api.http_fetch(ctx, opt);
    if !resp.success {
        return Err(resp.err_msg);
    }
    if !(200..300).contains(&resp.status_code) {
        return Err(format!("Spotify API HTTP {}: {}", resp.status_code, resp.body));
    }
    Ok((resp.status_code, resp.body))
}

fn get_json<T: for<'de> Deserialize<'de>>(ctx: &Context, api: &WoxApi, path: &str) -> Result<T, String> {
    let (_, body) = api_request(ctx, api, "GET", path, None)?;
    serde_json::from_str(&body).map_err(|e| format!("Failed to parse Spotify response: {e}"))
}

pub fn get_devices(ctx: &Context, api: &WoxApi) -> Result<DevicesResponse, String> {
    get_json(ctx, api, "/me/player/devices")
}

pub fn primary_device_id(ctx: &Context, api: &WoxApi) -> Option<String> {
    let devices = get_devices(ctx, api).ok()?.devices;
    devices
        .iter()
        .find(|d| d.is_active)
        .or_else(|| devices.first())
        .and_then(|d| d.id.clone())
}

pub fn activate_device(ctx: &Context, api: &WoxApi, device_id: &str) -> Result<(), String> {
    let body = serde_json::json!({ "device_ids": [device_id] }).to_string();
    api_request(ctx, api, "PUT", "/me/player", Some(body))?;
    Ok(())
}

pub fn get_currently_playing(
    ctx: &Context,
    api: &WoxApi,
) -> Result<Option<CurrentlyPlayingResponse>, String> {
    let (status, body) = api_request(ctx, api, "GET", "/me/player/currently-playing", None)?;
    if status == 204 || body.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_str(&body)
        .map(Some)
        .map_err(|e| format!("Invalid currently-playing JSON: {e}"))
}

pub fn skip_next(ctx: &Context, api: &WoxApi) -> Result<(), String> {
    let path = match primary_device_id(ctx, api) {
        Some(id) => format!("/me/player/next?device_id={}", url_encode(&id)),
        None => "/me/player/next".to_string(),
    };
    api_request(ctx, api, "POST", &path, None)?;
    Ok(())
}

pub fn skip_previous(ctx: &Context, api: &WoxApi) -> Result<(), String> {
    let path = match primary_device_id(ctx, api) {
        Some(id) => format!("/me/player/previous?device_id={}", url_encode(&id)),
        None => "/me/player/previous".to_string(),
    };
    api_request(ctx, api, "POST", &path, None)?;
    Ok(())
}

pub fn pause_playback(ctx: &Context, api: &WoxApi) -> Result<(), String> {
    let path = match primary_device_id(ctx, api) {
        Some(id) => format!("/me/player/pause?device_id={}", url_encode(&id)),
        None => "/me/player/pause".to_string(),
    };
    api_request(ctx, api, "PUT", &path, None)?;
    Ok(())
}

pub fn resume_playback(ctx: &Context, api: &WoxApi) -> Result<(), String> {
    let path = match primary_device_id(ctx, api) {
        Some(id) => format!("/me/player/play?device_id={}", url_encode(&id)),
        None => "/me/player/play".to_string(),
    };
    api_request(ctx, api, "PUT", &path, None)?;
    Ok(())
}

pub fn play_uri(ctx: &Context, api: &WoxApi, uri: &str) -> Result<(), String> {
    let path = match primary_device_id(ctx, api) {
        Some(id) => format!("/me/player/play?device_id={}", url_encode(&id)),
        None => "/me/player/play".to_string(),
    };
    let body = if uri.starts_with("spotify:track:") {
        serde_json::json!({ "uris": [uri] }).to_string()
    } else {
        serde_json::json!({ "context_uri": uri }).to_string()
    };
    api_request(ctx, api, "PUT", &path, Some(body))?;
    Ok(())
}

pub fn get_user_queue(ctx: &Context, api: &WoxApi) -> Result<QueueResponse, String> {
    get_json(ctx, api, "/me/player/queue")
}

pub fn get_recently_played(ctx: &Context, api: &WoxApi) -> Result<RecentlyPlayedResponse, String> {
    get_json(
        ctx,
        api,
        &format!("/me/player/recently-played?limit=10&before={}", now_ms()),
    )
}

pub fn search_catalog(ctx: &Context, api: &WoxApi, query: &str) -> Result<SearchResponse, String> {
    get_json(
        ctx,
        api,
        &format!(
            "/search?q={}&type=album,artist,playlist,track&limit=5",
            url_encode(query)
        ),
    )
}

pub fn get_profile(ctx: &Context, api: &WoxApi) -> Result<UserProfile, String> {
    get_json(ctx, api, "/me")
}

pub fn get_user_playlists(ctx: &Context, api: &WoxApi) -> Result<Paging<Playlist>, String> {
    get_json(ctx, api, "/me/playlists")
}

pub fn get_followed_artists(ctx: &Context, api: &WoxApi) -> Result<FollowedArtistsResponse, String> {
    get_json(ctx, api, "/me/following?type=artist")
}

pub fn get_saved_tracks(ctx: &Context, api: &WoxApi) -> Result<Paging<SavedTrackItem>, String> {
    get_json(ctx, api, "/me/tracks")
}

pub fn get_saved_albums(ctx: &Context, api: &WoxApi) -> Result<Paging<SavedAlbumItem>, String> {
    get_json(ctx, api, "/me/albums")
}

pub fn follow_playlist(ctx: &Context, api: &WoxApi, playlist_id: &str) -> Result<(), String> {
    api_request(
        ctx,
        api,
        "PUT",
        &format!("/playlists/{}/followers", url_encode(playlist_id)),
        Some("{}".to_string()),
    )?;
    Ok(())
}

pub fn follow_artist(ctx: &Context, api: &WoxApi, artist_id: &str) -> Result<(), String> {
    api_request(
        ctx,
        api,
        "PUT",
        &format!("/me/following?type=artist&ids={}", url_encode(artist_id)),
        None,
    )?;
    Ok(())
}
