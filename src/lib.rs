mod spotify;
mod widget;

use spotify::{
    activate_device, clear_stored_token, ensure_valid_token, exchange_code_for_token,
    follow_artist, follow_playlist, get_currently_playing, get_devices, get_followed_artists,
    get_profile, get_recently_played, get_saved_albums, get_saved_tracks, get_user_playlists,
    get_user_queue, pause_playback, play_uri, resume_playback, search_catalog, skip_next,
    skip_previous, start_auth, Album, Artist, Device, Playlist, Track, CLIENT_ID_SETTING_KEY,
};
use std::collections::HashMap;
use wox_plugin::{
    export_wox_plugin, Context, GetWidgetSnapshotsOption, GetWidgetSnapshotsResult, InitParams,
    LogLevel, PlainQuery, PluginResult, Query, QueryResponse, QueryResult, QueryResultAction,
    QueryResultRestore, RestoreQueryResultRequest, RunWidgetActionOption, RunWidgetActionResult,
    WoxApi, WoxImage, WoxPlugin, WoxPreview,
};

const PAUSE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><defs><mask id="ipTPauseOne0"><g fill="none" stroke="#fff" stroke-linejoin="round" stroke-width="4"><path fill="#555" d="M24 44c11.046 0 20-8.954 20-20S35.046 4 24 4S4 12.954 4 24s8.954 20 20 20Z"/><path stroke-linecap="round" d="M19 18v12m10-12v12"/></g></mask></defs><path fill="#f33939" d="M0 0h48v48H0z" mask="url(#ipTPauseOne0)"/></svg>"##;
const NEXT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 32 32"><path fill="#06ac11" d="m16 8l-1.43 1.393L20.15 15H8v2h12.15l-5.58 5.573L16 24l8-8z"/><path fill="#06ac11" d="M16 30a14 14 0 1 1 14-14a14.016 14.016 0 0 1-14 14m0-26a12 12 0 1 0 12 12A12.014 12.014 0 0 0 16 4"/></svg>"##;
const PREV_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 32 32"><path fill="#06ac11" d="m16 8l1.43 1.393L11.85 15H24v2H11.85l5.58 5.573L16 24l-8-8z"/><path fill="#06ac11" d="M16 30a14 14 0 1 1 14-14a14.016 14.016 0 0 1-14 14m0-26a12 12 0 1 0 12 12A12.014 12.014 0 0 0 16 4"/></svg>"##;
const PLAY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24"><path fill="#06ac11" d="M6 18V6h2v12zm4 0l10-6l-10-6z"/></svg>"##;
const FOLLOW_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path fill="#f44336" d="M34 9c-4.2 0-7.9 2.1-10 5.4C21.9 11.1 18.2 9 14 9C7.4 9 2 14.4 2 21c0 11.9 22 24 22 24s22-12 22-24c0-6.6-5.4-12-12-12"/></svg>"##;
const AUTH_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M24.393 26.472L29.01 41.21l-.732 1.29l-5-2.515l-4.047-14.158"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M24.393 26.472c-6.605.37-12.467-3.46-11.261-11.166"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M9.675 19.277a7.41 7.41 0 1 1 11.133-5.334"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="m29.337 19.411l12.554 11.947l.05 2.497l-5.634.03l-10.95-10.738m-.013.005a7.112 7.112 0 0 1-9.601-6.661h0a7.11 7.11 0 0 1 7.11-7.111h0a7.11 7.11 0 0 1 7.112 7.11h0a7.1 7.1 0 0 1-.623 2.91"/></svg>"##;
const ACTIVATE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 20 20"><path fill="#06ac11" d="M10 2a.5.5 0 0 1 .5.5v15a.5.5 0 0 1-1 0v-15A.5.5 0 0 1 10 2m3.5 3a.5.5 0 0 1 .5.5v9a.5.5 0 0 1-1 0v-9a.5.5 0 0 1 .5-.5M7 5.5a.5.5 0 0 0-1 0v9a.5.5 0 0 0 1 0zM16.5 8a.5.5 0 0 1 .5.5v3a.5.5 0 0 1-1 0v-3a.5.5 0 0 1 .5-.5M4 8.5a.5.5 0 0 0-1 0v3a.5.5 0 0 0 1 0z"/></svg>"##;
const PLAYING_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#22c55e"/><path fill="#fff" d="M10 7v8.55A3.5 3.5 0 1 0 12 18V9h4V7z"/></svg>"##;

fn default_icon() -> WoxImage {
    WoxImage::relative_path("images/app.png")
}

fn format_duration(ms: i64) -> String {
    let total_secs = (ms.max(0) as f64 / 1000.0).round() as i64;
    let minutes = total_secs / 60;
    let seconds = total_secs % 60;
    format!("{minutes}:{seconds:02}")
}

fn artist_names(artists: &[spotify::SimplifiedArtist]) -> String {
    artists
        .iter()
        .map(|a| a.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn track_preview(track: &Track) -> WoxPreview {
    let md = track
        .album
        .images
        .first()
        .map(|img| format!("![{}]({})", track.album.name, img.url))
        .unwrap_or_default();
    let mut preview = WoxPreview::markdown(md);
    preview
        .preview_properties
        .insert("Album".to_string(), track.album.name.clone());
    preview
        .preview_properties
        .insert("Duration".to_string(), format_duration(track.duration_ms));
    preview
        .preview_properties
        .insert("Release".to_string(), track.album.release_date.clone());
    preview
}

fn build_device_result(
    ctx: &Context,
    api: &WoxApi,
    device: &Device,
    raw_query: Option<&str>,
) -> QueryResult {
    let title = if device.is_active {
        format!("{} - Active", device.name)
    } else {
        device.name.clone()
    };
    let device_id = device.id.clone().unwrap_or_default();
    let is_active = device.is_active;
    let raw_q = raw_query.map(String::from);
    let id_for_action = device_id.clone();

    let action = api
        .action(ctx, "Activate", move |act_ctx, act_api, _| {
            if !is_active && !id_for_action.is_empty() {
                if let Err(err) = activate_device(act_ctx, act_api, &id_for_action) {
                    act_api.log(act_ctx, LogLevel::Error, format!("Activate failed: {err}"));
                } else if let Some(ref rq) = raw_q {
                    act_api.change_query(act_ctx, PlainQuery::input(rq));
                }
            }
        })
        .with_icon(WoxImage::svg(ACTIVATE_SVG))
        .with_default(true);

    let mut res = QueryResult::new(title)
        .with_subtitle(&device.device_type)
        .with_icon(default_icon())
        .with_actions(vec![action]);
    if !device_id.is_empty() {
        let data = HashMap::from([
            ("kind".to_string(), "device".to_string()),
            ("id".to_string(), device_id.clone()),
        ]);
        res = res
            .with_identity_key(format!("spotify:device:{device_id}"))
            .with_restore(QueryResultRestore::new().with_dynamic(true).with_data(data));
    }
    res
}

fn build_now_playing_result(
    ctx: &Context,
    api: &WoxApi,
    track: &Track,
    is_playing: bool,
) -> QueryResult {
    let primary_action = if is_playing {
        api.action(ctx, "Pause", |act_ctx, act_api, _| {
            if let Err(err) = pause_playback(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PAUSE_SVG))
        .with_default(true)
    } else {
        api.action(ctx, "Resume", |act_ctx, act_api, _| {
            if let Err(err) = resume_playback(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true)
    };

    let next_action = api
        .action(ctx, "Next", |act_ctx, act_api, _| {
            if let Err(err) = skip_next(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(NEXT_SVG));

    let prev_action = api
        .action(ctx, "Previous", |act_ctx, act_api, _| {
            if let Err(err) = skip_previous(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PREV_SVG));

    QueryResult::new(&track.name)
        .with_subtitle(format!("by {}", artist_names(&track.artists)))
        .with_icon(WoxImage::svg(PLAYING_SVG))
        .with_preview(track_preview(track))
        .with_group("Playing", 100)
        .with_identity_key("spotify:now-playing")
        .with_restore(
            QueryResultRestore::new()
                .with_dynamic(true)
                .with_data(HashMap::from([("kind".to_string(), "now-playing".to_string())])),
        )
        .with_actions(vec![primary_action, next_action, prev_action])
}

fn build_track_result(
    ctx: &Context,
    api: &WoxApi,
    track: &Track,
    group: Option<(&str, i64)>,
) -> QueryResult {
    let uri = track.uri.clone();
    let play_action = api
        .action(ctx, "Play", move |act_ctx, act_api, _| {
            if let Err(err) = play_uri(act_ctx, act_api, &uri) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true);

    let mut res = QueryResult::new(&track.name)
        .with_subtitle(format!("by {}", artist_names(&track.artists)))
        .with_icon(default_icon())
        .with_preview(track_preview(track))
        .with_actions(vec![play_action]);
    if let Some((g, gs)) = group {
        res = res.with_group(g, gs);
    }
    let id = if !track.id.is_empty() {
        track.id.as_str()
    } else {
        track.uri.as_str()
    };
    if !id.is_empty() {
        res = res.with_identity_key(format!("spotify:track:{id}"));
    }
    if !track.uri.is_empty() {
        let data = HashMap::from([
            ("kind".to_string(), "track".to_string()),
            ("id".to_string(), track.id.clone()),
            ("uri".to_string(), track.uri.clone()),
        ]);
        res = res.with_restore(QueryResultRestore::new().with_data(data));
    }
    res
}

fn build_playlist_result(
    ctx: &Context,
    api: &WoxApi,
    item: &Playlist,
    group: Option<(&str, i64)>,
    include_follow: bool,
) -> QueryResult {
    let uri = item.uri.clone();
    let mut actions = vec![api
        .action(ctx, "Play", move |act_ctx, act_api, _| {
            if let Err(err) = play_uri(act_ctx, act_api, &uri) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true)];
    if include_follow {
        let pid = item.id.clone();
        actions.push(
            api.action(ctx, "Follow", move |act_ctx, act_api, _| {
                if let Err(err) = follow_playlist(act_ctx, act_api, &pid) {
                    act_api.log(act_ctx, LogLevel::Error, err);
                }
            })
            .with_icon(WoxImage::svg(FOLLOW_SVG)),
        );
    }

    let md = item
        .images
        .first()
        .map(|img| format!("![{}]({})", item.name, img.url))
        .unwrap_or_default();
    let data = HashMap::from([
        ("kind".to_string(), "playlist".to_string()),
        ("id".to_string(), item.id.clone()),
        ("uri".to_string(), item.uri.clone()),
    ]);

    let mut res = QueryResult::new(&item.name)
        .with_icon(default_icon())
        .with_preview(WoxPreview::markdown(md))
        .with_identity_key(format!("spotify:playlist:{}", item.id))
        .with_restore(QueryResultRestore::new().with_data(data))
        .with_actions(actions);
    if let Some((g, gs)) = group {
        res = res.with_group(g, gs);
    }
    res
}

fn build_artist_result(
    ctx: &Context,
    api: &WoxApi,
    item: &Artist,
    group: Option<(&str, i64)>,
    score: Option<i64>,
    include_follow: bool,
) -> QueryResult {
    let uri = item.uri.clone();
    let mut actions = vec![api
        .action(ctx, "Play", move |act_ctx, act_api, _| {
            if let Err(err) = play_uri(act_ctx, act_api, &uri) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true)];
    if include_follow {
        let aid = item.id.clone();
        actions.push(
            api.action(ctx, "Follow", move |act_ctx, act_api, _| {
                if let Err(err) = follow_artist(act_ctx, act_api, &aid) {
                    act_api.log(act_ctx, LogLevel::Error, err);
                }
            })
            .with_icon(WoxImage::svg(FOLLOW_SVG)),
        );
    }

    let md = item
        .images
        .first()
        .map(|img| format!("![{}]({})", item.name, img.url))
        .unwrap_or_default();
    let mut preview = WoxPreview::markdown(md);
    preview
        .preview_properties
        .insert("Followers".to_string(), item.followers.total.to_string());
    preview
        .preview_properties
        .insert("Popularity".to_string(), item.popularity.to_string());

    let data = HashMap::from([
        ("kind".to_string(), "artist".to_string()),
        ("id".to_string(), item.id.clone()),
        ("uri".to_string(), item.uri.clone()),
    ]);

    let mut res = QueryResult::new(&item.name)
        .with_icon(default_icon())
        .with_preview(preview)
        .with_identity_key(format!("spotify:artist:{}", item.id))
        .with_restore(QueryResultRestore::new().with_data(data))
        .with_actions(actions);
    if let Some((g, gs)) = group {
        res = res.with_group(g, gs);
    }
    if let Some(s) = score {
        res = res.with_score(s);
    }
    res
}

fn build_album_result(
    ctx: &Context,
    api: &WoxApi,
    item: &Album,
    group: Option<(&str, i64)>,
) -> QueryResult {
    let uri = item.uri.clone();
    let action = api
        .action(ctx, "Play", move |act_ctx, act_api, _| {
            if let Err(err) = play_uri(act_ctx, act_api, &uri) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true);

    let md = item
        .images
        .first()
        .map(|img| format!("![{}]({})", item.name, img.url))
        .unwrap_or_default();
    let data = HashMap::from([
        ("kind".to_string(), "album".to_string()),
        ("id".to_string(), item.id.clone()),
        ("uri".to_string(), item.uri.clone()),
    ]);

    let mut res = QueryResult::new(&item.name)
        .with_subtitle(format!("by {}", artist_names(&item.artists)))
        .with_icon(default_icon())
        .with_preview(WoxPreview::markdown(md))
        .with_identity_key(format!("spotify:album:{}", item.id))
        .with_restore(QueryResultRestore::new().with_data(data))
        .with_actions(vec![action]);
    if let Some((g, gs)) = group {
        res = res.with_group(g, gs);
    }
    res
}

fn build_next_command_result(ctx: &Context, api: &WoxApi) -> QueryResult {
    let action = api
        .action(ctx, "Next", |act_ctx, act_api, _| {
            if let Err(err) = skip_next(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(NEXT_SVG))
        .with_default(true);
    QueryResult::new("Skip to next")
        .with_icon(default_icon())
        .with_identity_key("spotify:command:next")
        .with_restore(QueryResultRestore::new().with_data(HashMap::from([
            ("kind".to_string(), "command".to_string()),
            ("command".to_string(), "next".to_string()),
        ])))
        .with_actions(vec![action])
}

fn build_prev_command_result(ctx: &Context, api: &WoxApi) -> QueryResult {
    let action = api
        .action(ctx, "Previous", |act_ctx, act_api, _| {
            if let Err(err) = skip_previous(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PREV_SVG))
        .with_default(true);
    QueryResult::new("Skip to previous")
        .with_icon(default_icon())
        .with_identity_key("spotify:command:prev")
        .with_restore(QueryResultRestore::new().with_data(HashMap::from([
            ("kind".to_string(), "command".to_string()),
            ("command".to_string(), "prev".to_string()),
        ])))
        .with_actions(vec![action])
}

fn build_toggle_command_result(ctx: &Context, api: &WoxApi, is_playing: bool) -> QueryResult {
    let action = if is_playing {
        api.action(ctx, "Pause", |act_ctx, act_api, _| {
            if let Err(err) = pause_playback(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PAUSE_SVG))
        .with_default(true)
    } else {
        api.action(ctx, "Resume", |act_ctx, act_api, _| {
            if let Err(err) = resume_playback(act_ctx, act_api) {
                act_api.log(act_ctx, LogLevel::Error, err);
            }
        })
        .with_icon(WoxImage::svg(PLAY_SVG))
        .with_default(true)
    };
    QueryResult::new(if is_playing { "Pause" } else { "Resume" })
        .with_icon(default_icon())
        .with_identity_key("spotify:command:toggle")
        .with_restore(
            QueryResultRestore::new()
                .with_dynamic(true)
                .with_data(HashMap::from([
                    ("kind".to_string(), "command".to_string()),
                    ("command".to_string(), "toggle".to_string()),
                ])),
        )
        .with_actions(vec![action])
}

fn query_me(ctx: &Context, api: &WoxApi) -> Vec<QueryResult> {
    let mut results = Vec::new();

    if let Ok(profile) = get_profile(ctx, api) {
        let icon = profile
            .images
            .first()
            .map(|img| WoxImage::url(&img.url))
            .unwrap_or_else(default_icon);
        let mut preview = WoxPreview::markdown("");
        preview
            .preview_properties
            .insert("UserId".to_string(), profile.id);
        preview
            .preview_properties
            .insert("Email".to_string(), profile.email);
        results.push(
            QueryResult::new(profile.display_name)
                .with_icon(icon)
                .with_group("User", 100)
                .with_preview(preview),
        );
    }

    if let Ok(playlists) = get_user_playlists(ctx, api) {
        for item in playlists.items {
            results.push(build_playlist_result(
                ctx,
                api,
                &item,
                Some(("Playlists", 90)),
                false,
            ));
        }
    }

    if let Ok(artists) = get_followed_artists(ctx, api) {
        for item in artists.artists.items {
            results.push(build_artist_result(
                ctx,
                api,
                &item,
                Some(("Artists", 80)),
                Some(item.popularity),
                false,
            ));
        }
    }

    if let Ok(tracks) = get_saved_tracks(ctx, api) {
        for item in tracks.items {
            results.push(build_track_result(
                ctx,
                api,
                &item.track,
                Some(("Tracks", 70)),
            ));
        }
    }

    if let Ok(albums) = get_saved_albums(ctx, api) {
        for item in albums.items {
            results.push(build_album_result(
                ctx,
                api,
                &item.album,
                Some(("Albums", 60)),
            ));
        }
    }

    results
}

fn query_playing(ctx: &Context, api: &WoxApi) -> Vec<QueryResult> {
    match get_currently_playing(ctx, api) {
        Ok(Some(current)) => {
            let mut results = Vec::new();
            if let Some(track) = current.item {
                results.push(build_now_playing_result(ctx, api, &track, current.is_playing));
            }
            if let Ok(queue) = get_user_queue(ctx, api) {
                for track in queue.queue {
                    results.push(build_track_result(ctx, api, &track, Some(("Queue", 90))));
                }
            }
            if results.is_empty() {
                query_me(ctx, api)
            } else {
                results
            }
        }
        _ => query_me(ctx, api),
    }
}

fn query_search(ctx: &Context, api: &WoxApi, search: &str) -> Vec<QueryResult> {
    if search.trim().is_empty() {
        return vec![QueryResult::new("Search")
            .with_subtitle("enter a search query")
            .with_icon(default_icon())];
    }
    let Ok(found) = search_catalog(ctx, api, search) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    if let Some(playlists) = found.playlists {
        for item in playlists.items.into_iter().flatten().take(5) {
            results.push(build_playlist_result(
                ctx,
                api,
                &item,
                Some(("Playlists", 170)),
                true,
            ));
        }
    }
    if let Some(artists) = found.artists {
        for item in artists.items.into_iter().take(5) {
            results.push(build_artist_result(
                ctx,
                api,
                &item,
                Some(("Artists", 150)),
                None,
                true,
            ));
        }
    }
    if let Some(tracks) = found.tracks {
        for item in tracks.items.into_iter().take(5) {
            results.push(build_track_result(ctx, api, &item, Some(("Tracks", 100))));
        }
    }
    if let Some(albums) = found.albums {
        for item in albums.items.into_iter().take(5) {
            results.push(build_album_result(ctx, api, &item, Some(("Albums", 90))));
        }
    }
    results
}

#[derive(Default)]
pub struct SpotifyPlugin;

impl WoxPlugin for SpotifyPlugin {
    fn init(&mut self, ctx: &Context, api: &WoxApi, _params: InitParams) -> PluginResult<()> {
        api.on_deep_link(
            ctx,
            Box::new(|dl_ctx, dl_api, params| {
                let action = params.get("action").map(String::as_str).unwrap_or("");
                if action != "spotify-auth" {
                    dl_api.log(
                        dl_ctx,
                        LogLevel::Info,
                        format!("unknown Spotify deeplink action: {action}"),
                    );
                    return;
                }
                let code = params.get("code").map(String::as_str).unwrap_or("");
                if code.is_empty() {
                    dl_api.log(dl_ctx, LogLevel::Error, "no code received in Spotify deeplink");
                    return;
                }
                match exchange_code_for_token(dl_ctx, dl_api, code) {
                    Ok(_) => {
                        dl_api.show_app(dl_ctx);
                        dl_api.change_query(dl_ctx, PlainQuery::input("spotify "));
                    }
                    Err(err) => {
                        dl_api.log(dl_ctx, LogLevel::Error, err);
                    }
                }
            }),
        );

        api.on_setting_changed(ctx, |setting_ctx, setting_api, key, _value| {
            if key == CLIENT_ID_SETTING_KEY {
                clear_stored_token(setting_ctx, setting_api);
            }
        });

        Ok(())
    }

    fn query(&mut self, ctx: &Context, api: &WoxApi, query: Query) -> PluginResult<QueryResponse> {
        if query.command == "auth" || ensure_valid_token(ctx, api).is_none() {
            let auth_action = api
                .action(ctx, "Auth", |act_ctx, act_api, _| {
                    start_auth(act_ctx, act_api);
                })
                .with_icon(WoxImage::svg(AUTH_SVG))
                .with_default(true);
            return Ok(QueryResponse::from_results(vec![QueryResult::new("Authenticate")
                .with_subtitle(format!("select this to authenticate{}", query.search))
                .with_icon(default_icon())
                .with_actions(vec![auth_action])]));
        }

        let results = match query.command.as_str() {
            "devices" => match get_devices(ctx, api) {
                Ok(resp) => resp
                    .devices
                    .iter()
                    .map(|d| build_device_result(ctx, api, d, Some(&query.raw_query)))
                    .collect(),
                Err(err) => {
                    api.log(ctx, LogLevel::Error, err);
                    Vec::new()
                }
            },
            "next" => vec![build_next_command_result(ctx, api)],
            "prev" => vec![build_prev_command_result(ctx, api)],
            "queue" => match get_user_queue(ctx, api) {
                Ok(q) => q
                    .queue
                    .iter()
                    .map(|t| build_track_result(ctx, api, t, None))
                    .collect(),
                Err(err) => {
                    api.log(ctx, LogLevel::Error, err);
                    Vec::new()
                }
            },
            "recent" => match get_recently_played(ctx, api) {
                Ok(r) => r
                    .items
                    .iter()
                    .map(|i| build_track_result(ctx, api, &i.track, None))
                    .collect(),
                Err(err) => {
                    api.log(ctx, LogLevel::Error, err);
                    Vec::new()
                }
            },
            "search" => query_search(ctx, api, &query.search),
            "me" => query_me(ctx, api),
            "toggle" => match get_currently_playing(ctx, api) {
                Ok(Some(c)) => vec![build_toggle_command_result(ctx, api, c.is_playing)],
                _ => Vec::new(),
            },
            _ => query_playing(ctx, api),
        };

        Ok(QueryResponse::from_results(results))
    }

    fn restore_query_result(
        &mut self,
        ctx: &Context,
        api: &WoxApi,
        request: RestoreQueryResultRequest,
    ) -> PluginResult<Option<QueryResult>> {
        let kind = request.data.get("kind").map(String::as_str).unwrap_or("");
        match kind {
            "command" => match request.data.get("command").map(String::as_str).unwrap_or("") {
                "next" => Ok(Some(build_next_command_result(ctx, api))),
                "prev" => Ok(Some(build_prev_command_result(ctx, api))),
                "toggle" => {
                    if ensure_valid_token(ctx, api).is_none() {
                        return Err("Spotify authentication required".to_string());
                    }
                    let is_playing = get_currently_playing(ctx, api)?
                        .map(|c| c.is_playing)
                        .unwrap_or(false);
                    Ok(Some(build_toggle_command_result(ctx, api, is_playing)))
                }
                _ => Ok(None),
            },
            "now-playing" => {
                if ensure_valid_token(ctx, api).is_none() {
                    return Err("Spotify authentication required".to_string());
                }
                let Some(current) = get_currently_playing(ctx, api)? else {
                    return Ok(None);
                };
                let Some(track) = current.item else {
                    return Ok(None);
                };
                if !track.item_type.is_empty() && track.item_type != "track" {
                    return Ok(None);
                }
                Ok(Some(build_now_playing_result(
                    ctx,
                    api,
                    &track,
                    current.is_playing,
                )))
            }
            "device" => {
                if ensure_valid_token(ctx, api).is_none() {
                    return Err("Spotify authentication required".to_string());
                }
                let Some(device_id) = request.data.get("id").filter(|s| !s.is_empty()) else {
                    return Ok(None);
                };
                let devices = get_devices(ctx, api)?;
                let Some(device) = devices
                    .devices
                    .iter()
                    .find(|d| d.id.as_deref() == Some(device_id.as_str()))
                else {
                    return Err(format!("Spotify device unavailable: {device_id}"));
                };
                Ok(Some(build_device_result(ctx, api, device, None)))
            }
            "track" | "album" | "artist" | "playlist" => {
                let Some(uri) = request.data.get("uri").cloned().filter(|u| !u.is_empty()) else {
                    return Ok(None);
                };
                let mut actions: Vec<QueryResultAction> = vec![api
                    .action(ctx, "Play", move |act_ctx, act_api, _| {
                        if let Err(err) = play_uri(act_ctx, act_api, &uri) {
                            act_api.log(act_ctx, LogLevel::Error, err);
                        }
                    })
                    .with_icon(WoxImage::svg(PLAY_SVG))
                    .with_default(true)];
                if kind == "playlist" {
                    if let Some(pid) = request.data.get("id").cloned().filter(|s| !s.is_empty()) {
                        actions.push(
                            api.action(ctx, "Follow", move |act_ctx, act_api, _| {
                                if let Err(err) = follow_playlist(act_ctx, act_api, &pid) {
                                    act_api.log(act_ctx, LogLevel::Error, err);
                                }
                            })
                            .with_icon(WoxImage::svg(FOLLOW_SVG)),
                        );
                    }
                } else if kind == "artist" {
                    if let Some(aid) = request.data.get("id").cloned().filter(|s| !s.is_empty()) {
                        actions.push(
                            api.action(ctx, "Follow", move |act_ctx, act_api, _| {
                                if let Err(err) = follow_artist(act_ctx, act_api, &aid) {
                                    act_api.log(act_ctx, LogLevel::Error, err);
                                }
                            })
                            .with_icon(WoxImage::svg(FOLLOW_SVG)),
                        );
                    }
                }
                Ok(Some(
                    QueryResult::new(request.title)
                        .with_subtitle(request.sub_title)
                        .with_icon(request.icon)
                        .with_identity_key(request.identity_key)
                        .with_restore(QueryResultRestore::new().with_data(request.data))
                        .with_actions(actions),
                ))
            }
            _ => Ok(None),
        }
    }

    fn get_widget_snapshots(
        &mut self,
        ctx: &Context,
        api: &WoxApi,
        option: GetWidgetSnapshotsOption,
    ) -> PluginResult<GetWidgetSnapshotsResult> {
        widget::snapshots(ctx, api, option)
    }

    fn run_widget_action(
        &mut self,
        ctx: &Context,
        api: &WoxApi,
        option: RunWidgetActionOption,
    ) -> PluginResult<RunWidgetActionResult> {
        widget::widget_action(ctx, api, option)
    }
}

export_wox_plugin!(SpotifyPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use spotify::{base64url_encode_no_pad, build_authorize_url, sha256};

    #[test]
    fn sha256_matches_standard_rfc_pkce_vector() {
        // RFC 7636 Appendix B test vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let digest = sha256(verifier.as_bytes());
        let challenge = base64url_encode_no_pad(&digest);
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn builds_authorize_url_with_configured_client_id() {
        let url = build_authorize_url("my-client-id", "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
        assert!(url.starts_with("https://accounts.spotify.com/authorize?"));
        assert!(url.contains("client_id=my-client-id"));
        assert!(url.contains("code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"));
        assert!(url.contains("code_challenge_method=S256"));
    }

    #[test]
    fn formats_track_duration_mm_ss() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(65_000), "1:05");
        assert_eq!(format_duration(215_400), "3:35");
    }
}
