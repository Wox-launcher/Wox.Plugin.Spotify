use crate::spotify::{
    ensure_valid_token, get_currently_playing, get_recently_played, now_ms, pause_playback,
    play_uri, resume_playback, skip_next, skip_previous, start_auth, CurrentlyPlayingResponse,
    Track,
};
use crate::{artist_names, format_duration};
use std::collections::HashSet;
use wox_plugin::{
    Context, GetWidgetSnapshotsOption, GetWidgetSnapshotsResult, PluginResult,
    RunWidgetActionOption, RunWidgetActionResult, WidgetAction, WidgetClock, WidgetEmptyState,
    WidgetItem, WidgetMedia, WidgetSnapshot, WoxApi,
};

pub const NOW_PLAYING_WIDGET_ID: &str = "now-playing";
pub const RECENT_TRACKS_WIDGET_ID: &str = "recent-tracks";

const ACTION_AUTH: &str = "auth";
const ACTION_RESUME: &str = "resume";
const APP_ICON: &str = "relative:images/app.png";
const MAX_ITEMS: usize = 12;

fn auth_snapshot() -> WidgetSnapshot {
    WidgetSnapshot {
        empty_state: Some(WidgetEmptyState {
            title: "i18n:widget_auth_title".into(),
            subtitle: Some("i18n:widget_auth_subtitle".into()),
            ..Default::default()
        }),
        card_action_ids: Some(vec![ACTION_AUTH.into()]),
        actions: Some(vec![WidgetAction {
            id: ACTION_AUTH.into(),
            title: "i18n:widget_action_auth".into(),
            ..Default::default()
        }]),
        ..Default::default()
    }
}

fn build_now_playing_card(
    current: Option<&CurrentlyPlayingResponse>,
    observed_at_ms: i64,
) -> WidgetSnapshot {
    let Some(playback) = current else {
        return idle_media_card();
    };
    let Some(track) = playback.item.as_ref().filter(|t| !t.name.is_empty()) else {
        return idle_media_card();
    };

    let target = if !track.id.is_empty() {
        track.id.as_str()
    } else if !track.uri.is_empty() {
        track.uri.as_str()
    } else {
        "current"
    };
    let (play_pause_id, play_pause_title) = if playback.is_playing {
        (format!("pause/{target}"), "i18n:widget_action_pause")
    } else {
        (format!("play/{target}"), "i18n:widget_action_play")
    };
    let prev_id = format!("previous/{target}");
    let next_id = format!("next/{target}");

    let duration_ms = track.duration_ms.max(0);
    let raw_elapsed = playback.progress_ms.unwrap_or(0).max(0);
    let elapsed_ms = if duration_ms > 0 {
        raw_elapsed.min(duration_ms)
    } else {
        raw_elapsed
    };
    let subtitle = {
        let artists = artist_names(&track.artists);
        if !artists.is_empty() {
            Some(artists)
        } else if !track.album.name.is_empty() {
            Some(track.album.name.clone())
        } else {
            None
        }
    };
    let cover = track
        .album
        .images
        .first()
        .filter(|img| !img.url.is_empty())
        .map(|img| format!("url:{}", img.url));

    WidgetSnapshot {
        media: Some(WidgetMedia {
            app_icon: Some(APP_ICON.into()),
            title: track.name.clone(),
            subtitle,
            cover,
            position: Some(WidgetClock {
                elapsed_ms,
                duration_ms: (duration_ms > 0).then_some(duration_ms),
                observed_at_ms: Some(observed_at_ms.max(1)),
                running: Some(playback.is_playing),
                ..Default::default()
            }),
            play_pause_action_id: Some(play_pause_id.clone()),
            previous_action_id: Some(prev_id.clone()),
            next_action_id: Some(next_id.clone()),
        }),
        card_action_ids: Some(vec![]),
        actions: Some(vec![
            WidgetAction {
                id: play_pause_id,
                title: play_pause_title.into(),
                ..Default::default()
            },
            WidgetAction {
                id: prev_id,
                title: "i18n:widget_action_previous".into(),
                ..Default::default()
            },
            WidgetAction {
                id: next_id,
                title: "i18n:widget_action_next".into(),
                ..Default::default()
            },
        ]),
        ..Default::default()
    }
}

fn idle_media_card() -> WidgetSnapshot {
    WidgetSnapshot {
        empty_state: Some(WidgetEmptyState {
            title: "i18n:widget_idle_title".into(),
            subtitle: Some("i18n:widget_idle_subtitle".into()),
            ..Default::default()
        }),
        media: Some(WidgetMedia {
            app_icon: Some(APP_ICON.into()),
            title: String::new(),
            play_pause_action_id: Some(ACTION_RESUME.into()),
            ..Default::default()
        }),
        card_action_ids: Some(vec![]),
        actions: Some(vec![WidgetAction {
            id: ACTION_RESUME.into(),
            title: "i18n:widget_action_play".into(),
            ..Default::default()
        }]),
        ..Default::default()
    }
}

fn build_recent_tracks_card(tracks: &[Track], play_label: &str) -> WidgetSnapshot {
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    let mut actions = Vec::new();

    for track in tracks {
        if track.name.is_empty() || track.uri.is_empty() || !seen.insert(track.uri.clone()) {
            continue;
        }
        let action_id = format!("play-uri/{}", track.uri);
        let subtitle = {
            let artists = artist_names(&track.artists);
            if !artists.is_empty() {
                Some(artists)
            } else if !track.album.name.is_empty() {
                Some(track.album.name.clone())
            } else {
                None
            }
        };
        let icon = track
            .album
            .images
            .last()
            .or_else(|| track.album.images.first())
            .filter(|img| !img.url.is_empty())
            .map(|img| format!("url:{}", img.url))
            .unwrap_or_else(|| APP_ICON.into());

        items.push(WidgetItem {
            id: track.uri.clone(),
            title: track.name.clone(),
            subtitle,
            accessory: (track.duration_ms > 0).then(|| format_duration(track.duration_ms)),
            icon: Some(icon),
            action_id: Some(action_id.clone()),
            ..Default::default()
        });
        actions.push(WidgetAction {
            id: action_id,
            title: play_label.replace("{title}", &track.name),
            toolbar_title: Some("i18n:widget_action_play".into()),
            search_aliases: Some(vec![format!("Play {}", track.name)]),
        });
        if items.len() == MAX_ITEMS {
            break;
        }
    }

    WidgetSnapshot {
        items: Some(items),
        actions: Some(actions),
        card_action_ids: Some(vec![]),
        empty_state: Some(WidgetEmptyState {
            title: "i18n:widget_recent_empty_title".into(),
            subtitle: Some("i18n:widget_recent_empty_subtitle".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(crate) fn snapshots(
    ctx: &Context,
    api: &WoxApi,
    option: GetWidgetSnapshotsOption,
) -> PluginResult<GetWidgetSnapshotsResult> {
    let authed = ensure_valid_token(ctx, api).is_some();
    let needs_now_playing = option
        .instances
        .iter()
        .any(|r| r.widget_id == NOW_PLAYING_WIDGET_ID);
    let needs_recent = option
        .instances
        .iter()
        .any(|r| r.widget_id == RECENT_TRACKS_WIDGET_ID);

    let now_playing_card = if needs_now_playing {
        if !authed {
            Some(Ok(auth_snapshot()))
        } else {
            Some(
                get_currently_playing(ctx, api)
                    .map(|cur| build_now_playing_card(cur.as_ref(), now_ms())),
            )
        }
    } else {
        None
    };

    let recent_card = if needs_recent {
        if !authed {
            Some(Ok(auth_snapshot()))
        } else {
            let play_label = {
                let t = api.get_translation(ctx, "widget_action_play_track");
                if t.is_empty() || t == "widget_action_play_track" {
                    "Play {title}".to_string()
                } else {
                    t
                }
            };
            Some(get_recently_played(ctx, api).map(|resp| {
                let tracks: Vec<Track> = resp.items.into_iter().map(|i| i.track).collect();
                build_recent_tracks_card(&tracks, &play_label)
            }))
        }
    } else {
        None
    };

    let mut out = Vec::new();
    for req in option.instances {
        let base = match req.widget_id.as_str() {
            NOW_PLAYING_WIDGET_ID => now_playing_card.as_ref(),
            RECENT_TRACKS_WIDGET_ID => recent_card.as_ref(),
            _ => None,
        };
        let Some(base) = base else {
            continue;
        };
        match base {
            Ok(card) => out.push(WidgetSnapshot {
                instance_id: req.instance_id,
                ..card.clone()
            }),
            Err(err) => out.push(WidgetSnapshot {
                instance_id: req.instance_id,
                error: Some(err.clone()),
                ..Default::default()
            }),
        }
    }
    Ok(GetWidgetSnapshotsResult { snapshots: out })
}

pub(crate) fn widget_action(
    ctx: &Context,
    api: &WoxApi,
    option: RunWidgetActionOption,
) -> PluginResult<RunWidgetActionResult> {
    if option.action_id == ACTION_AUTH {
        start_auth(ctx, api);
        return Ok(RunWidgetActionResult { success: true });
    }
    if ensure_valid_token(ctx, api).is_none() {
        return Ok(RunWidgetActionResult { success: false });
    }

    let ok = match option.widget_id.as_str() {
        NOW_PLAYING_WIDGET_ID => {
            if option.action_id == ACTION_RESUME || option.action_id.starts_with("play/") {
                resume_playback(ctx, api).is_ok()
            } else if option.action_id.starts_with("pause/") {
                pause_playback(ctx, api).is_ok()
            } else if option.action_id.starts_with("previous/") {
                skip_previous(ctx, api).is_ok()
            } else if option.action_id.starts_with("next/") {
                skip_next(ctx, api).is_ok()
            } else {
                false
            }
        }
        RECENT_TRACKS_WIDGET_ID => match option.action_id.strip_prefix("play-uri/") {
            Some(uri) if !uri.is_empty() => play_uri(ctx, api, uri).is_ok(),
            _ => false,
        },
        _ => false,
    };

    Ok(RunWidgetActionResult { success: ok })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spotify::{Album, ImageObject, SimplifiedArtist};

    fn sample_track(id: &str, name: &str) -> Track {
        Track {
            id: id.into(),
            name: name.into(),
            uri: format!("spotify:track:{id}"),
            item_type: "track".into(),
            duration_ms: 210_000,
            artists: vec![SimplifiedArtist {
                name: "Artist".into(),
            }],
            album: Album {
                name: "Album".into(),
                images: vec![ImageObject {
                    url: "https://i.scdn.co/image/cover".into(),
                }],
                ..Default::default()
            },
        }
    }

    #[test]
    fn now_playing_card_populates_media_and_transport_actions() {
        let cur = CurrentlyPlayingResponse {
            is_playing: true,
            progress_ms: Some(45_000),
            item: Some(sample_track("t1", "Song One")),
        };
        let card = build_now_playing_card(Some(&cur), 1_700_000_000_000);
        let media = card.media.as_ref().unwrap();
        assert_eq!(media.title, "Song One");
        assert_eq!(media.subtitle.as_deref(), Some("Artist"));
        assert_eq!(
            media.cover.as_deref(),
            Some("url:https://i.scdn.co/image/cover")
        );
        let pos = media.position.as_ref().unwrap();
        assert_eq!(pos.elapsed_ms, 45_000);
        assert_eq!(pos.duration_ms, Some(210_000));
        assert_eq!(pos.running, Some(true));
        let actions = card.actions.as_ref().unwrap();
        assert!(actions
            .iter()
            .any(|a| Some(&a.id) == media.play_pause_action_id.as_ref()));
        assert!(actions
            .iter()
            .any(|a| Some(&a.id) == media.previous_action_id.as_ref()));
        assert!(actions
            .iter()
            .any(|a| Some(&a.id) == media.next_action_id.as_ref()));
    }

    #[test]
    fn idle_now_playing_supports_empty_state_resume() {
        let card = build_now_playing_card(None, 1_700_000_000_000);
        assert!(card.empty_state.is_some());
        let media = card.media.as_ref().unwrap();
        assert!(media.title.is_empty());
        assert_eq!(media.play_pause_action_id.as_deref(), Some(ACTION_RESUME));
        assert_eq!(card.actions.as_ref().unwrap()[0].id, ACTION_RESUME);
    }

    #[test]
    fn recent_tracks_deduplicates_and_caps_to_twelve() {
        let mut tracks = vec![sample_track("dup", "Dup"), sample_track("dup", "Dup")];
        for i in 0..15 {
            tracks.push(sample_track(&format!("id{i}"), &format!("Track {i}")));
        }
        let card = build_recent_tracks_card(&tracks, "Play {title}");
        let items = card.items.unwrap();
        let actions = card.actions.unwrap();
        assert_eq!(items.len(), MAX_ITEMS);
        for item in &items {
            assert!(actions
                .iter()
                .any(|a| Some(&a.id) == item.action_id.as_ref()));
        }
    }
}
