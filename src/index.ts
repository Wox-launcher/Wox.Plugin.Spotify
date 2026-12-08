import { Context, MapString, NewContext, Plugin, PluginInitParams, PublicAPI, Query, RestoreQueryResultRequest, Result, WoxPreview } from "@wox-launcher/wox-plugin"
import {
  activateDevice,
  auth,
  clearAccessToken,
  getCurrentlyPlaying,
  getCurrentUserInfo,
  getDevices,
  getRecentlyPlayed,
  getUserQueue,
  isTokenValid,
  next,
  pause,
  play,
  previous,
  resume,
  search,
  startRefreshTokenScheduler,
  stopRefreshTokenScheduler,
  updateAccessToken,
  updateAccessTokenByCode
} from "./spotify"
import { AccessToken, Artist, Device, Track } from "@spotify/web-api-ts-sdk"
import { activateImg, authImg, followOrLoveImg, nextImg, pauseImg, playingImg, previousImg, resumeOrPlayImg } from "./asset"

let api: PublicAPI

const defaultIcon = {
  ImageType: "relative" as const,
  ImageData: "images/app.png"
}

const buildDeviceResult = (device: Device, ctx?: Context, rawQuery?: string): Result => {
  const result: Result = {
    Title: device.name + (device.is_active ? " - Active" : ""),
    SubTitle: device.type,
    Icon: defaultIcon,
    Actions: [
      {
        Name: "Activate",
        Icon: activateImg,
        Action: async () => {
          if (!device.is_active && device.id) {
            await activateDevice(device.id)
            if (ctx && rawQuery) {
              // wait 1 second for the device to be activated
              setTimeout(async () => {
                await api.ChangeQuery(ctx, { QueryType: "input", QueryText: rawQuery })
              }, 1000)
            }
          }
        }
      }
    ]
  }
  if (device.id) {
    result.IdentityKey = `spotify:device:${device.id}`
    result.Restore = {
      Dynamic: true,
      Data: {
        kind: "device",
        id: device.id
      }
    }
  }
  return result
}

const listDevices = async (ctx: Context, query: Query): Promise<Result[]> => {
  const devices = await getDevices()
  return devices.devices.map(device => buildDeviceResult(device, ctx, query.RawQuery))
}

const buildNowPlayingResult = (itemTrack: Track, isPlaying: boolean): Result => {
  return {
    IdentityKey: "spotify:now-playing",
    Title: `${itemTrack.name}`,
    SubTitle: `by ${itemTrack.artists.map(artist => artist.name).join(", ")}`,
    Icon: playingImg,
    Preview: getPreviewForTrack(itemTrack),
    Group: "Playing",
    GroupScore: 100,
    Restore: {
      Dynamic: true,
      Data: {
        kind: "now-playing"
      }
    },
    Actions: [
      isPlaying
        ? {
            Name: "Pause",
            Icon: pauseImg,
            Action: async () => {
              await pause()
            }
          }
        : {
            Name: "Resume",
            Icon: resumeOrPlayImg,
            Action: async () => {
              await resume()
            }
          },
      {
        Name: "Next",
        Icon: nextImg,
        Action: async () => {
          await next()
        }
      },
      {
        Name: "Previous",
        Icon: previousImg,
        Action: async () => {
          await previous()
        }
      }
    ]
  }
}

const buildTrackResult = (track: Track, options: { group?: string; groupScore?: number; includePlayAction?: boolean; logPlay?: boolean } = {}): Result => {
  const id = track.id || track.uri
  const result: Result = {
    Title: track.name,
    SubTitle: `by ${track.artists.map(artist => artist.name).join(", ")}`,
    Icon: defaultIcon,
    Preview: getPreviewForTrack(track),
    ...(options.group ? { Group: options.group } : {}),
    ...(options.groupScore !== undefined ? { GroupScore: options.groupScore } : {})
  }
  if (id) {
    result.IdentityKey = `spotify:track:${id}`
  }
  if (track.uri) {
    result.Restore = {
      Dynamic: false,
      Data: {
        kind: "track",
        id: track.id || "",
        uri: track.uri
      }
    }
  }
  if (options.includePlayAction !== false) {
    result.Actions = [
      {
        Name: "Play",
        Icon: resumeOrPlayImg,
        Action: async () => {
          if (options.logPlay) {
            await api.Log(NewContext(), "Info", `playing ${track.uri}`)
          }
          await play(track.uri)
        }
      }
    ]
  }
  return result
}

const buildPlaylistResult = (
  item: { id: string; name: string; uri: string; images: { url: string }[] },
  options: { group?: string; groupScore?: number; includeFollowAction?: boolean } = {}
): Result => {
  const actions: Result["Actions"] = [
    {
      Name: "Play",
      Icon: resumeOrPlayImg,
      Action: async () => {
        await play(item.uri)
      }
    }
  ]
  if (options.includeFollowAction) {
    actions.push({
      Name: "Follow",
      Icon: followOrLoveImg,
      Action: async () => {
        const user = await getCurrentUserInfo()
        await user.playlists.follow(item.id)
      }
    })
  }
  return {
    IdentityKey: `spotify:playlist:${item.id}`,
    Title: item.name,
    Icon: defaultIcon,
    ...(options.group ? { Group: options.group } : {}),
    ...(options.groupScore !== undefined ? { GroupScore: options.groupScore } : {}),
    Preview: {
      PreviewType: "markdown",
      PreviewData: `${item.images.length > 0 ? `![${item.name}](${item.images[0].url})` : ""}`,
      PreviewProperties: {}
    },
    Restore: {
      Dynamic: false,
      Data: {
        kind: "playlist",
        id: item.id,
        uri: item.uri
      }
    },
    Actions: actions
  }
}

const buildArtistResult = (item: Artist, options: { group?: string; groupScore?: number; score?: number; includeFollowAction?: boolean } = {}): Result => {
  const actions: Result["Actions"] = [
    {
      Name: "Play",
      Icon: resumeOrPlayImg,
      Action: async () => {
        await play(item.uri)
      }
    }
  ]
  if (options.includeFollowAction) {
    actions.push({
      Name: "Follow",
      Icon: followOrLoveImg,
      Action: async () => {
        const user = await getCurrentUserInfo()
        await user.followArtistsOrUsers([item.id], "artist")
      }
    })
  }
  return {
    IdentityKey: `spotify:artist:${item.id}`,
    Title: item.name,
    Icon: defaultIcon,
    ...(options.group ? { Group: options.group } : {}),
    ...(options.groupScore !== undefined ? { GroupScore: options.groupScore } : {}),
    ...(options.score !== undefined ? { Score: options.score } : {}),
    Preview: {
      PreviewType: "markdown",
      PreviewData: `${item.images.length > 0 ? `![${item.name}](${item.images[0].url})` : ""}`,
      PreviewProperties: {
        Followers: `${item.followers.total}`,
        Popularity: `${item.popularity}`
      }
    },
    Restore: {
      Dynamic: false,
      Data: {
        kind: "artist",
        id: item.id,
        uri: item.uri
      }
    },
    Actions: actions
  }
}

const buildAlbumResult = (
  item: { id: string; name: string; uri: string; artists: { name: string }[]; images: { url: string }[] },
  options: { group?: string; groupScore?: number } = {}
): Result => {
  return {
    IdentityKey: `spotify:album:${item.id}`,
    Title: item.name,
    SubTitle: `by ${item.artists.map(artist => artist.name).join(", ")}`,
    Icon: defaultIcon,
    ...(options.group ? { Group: options.group } : {}),
    ...(options.groupScore !== undefined ? { GroupScore: options.groupScore } : {}),
    Preview: {
      PreviewType: "markdown",
      PreviewData: `${item.images.length > 0 ? `![${item.name}](${item.images[0].url})` : ""}`,
      PreviewProperties: {}
    },
    Restore: {
      Dynamic: false,
      Data: {
        kind: "album",
        id: item.id,
        uri: item.uri
      }
    },
    Actions: [
      {
        Name: "Play",
        Icon: resumeOrPlayImg,
        Action: async () => {
          await play(item.uri)
        }
      }
    ]
  }
}

const buildNextCommandResult = (): Result => ({
  IdentityKey: "spotify:command:next",
  Title: "Skip to next",
  Icon: defaultIcon,
  Restore: {
    Dynamic: false,
    Data: {
      kind: "command",
      command: "next"
    }
  },
  Actions: [
    {
      Name: "Next",
      Icon: nextImg,
      Action: async () => {
        await next()
      }
    }
  ]
})

const buildPrevCommandResult = (): Result => ({
  IdentityKey: "spotify:command:prev",
  Title: "Skip to previous",
  Icon: defaultIcon,
  Restore: {
    Dynamic: false,
    Data: {
      kind: "command",
      command: "prev"
    }
  },
  Actions: [
    {
      Name: "Previous",
      Icon: previousImg,
      Action: async () => {
        await previous()
      }
    }
  ]
})

const buildToggleCommandResult = (isPlaying: boolean): Result => ({
  IdentityKey: "spotify:command:toggle",
  Title: isPlaying ? "Pause" : "Resume",
  Icon: defaultIcon,
  Restore: {
    Dynamic: true,
    Data: {
      kind: "command",
      command: "toggle"
    }
  },
  Actions: [
    isPlaying
      ? {
          Name: "Pause",
          Icon: pauseImg,
          Action: async () => {
            await pause()
          }
        }
      : {
          Name: "Resume",
          Icon: resumeOrPlayImg,
          Action: async () => {
            await resume()
          }
        }
  ]
})

const playing = async (): Promise<Result[]> => {
  const current = await getCurrentlyPlaying()
  if (current === null) {
    return me()
  }

  const itemTrack = current.item as Track
  const currentResult = buildNowPlayingResult(itemTrack, current.is_playing)

  const queue = await getUserQueue()
  const queueResult = queue.queue.map(item => buildTrackResult(item as Track, { group: "Queue", groupScore: 90 }))

  return [currentResult, ...queueResult]
}

const skipToNext = async (): Promise<Result[]> => {
  return [buildNextCommandResult()]
}

const skipToPrev = async (): Promise<Result[]> => {
  return [buildPrevCommandResult()]
}

const showRecent = async (): Promise<Result[]> => {
  const recent = await getRecentlyPlayed()
  return recent.items.map(item => buildTrackResult(item.track))
}

const showSearch = async (ctx: Context, query: Query): Promise<Result[]> => {
  if (query.Search === "") {
    return [
      {
        Title: "Search",
        SubTitle: "enter a search query",
        Icon: defaultIcon
      }
    ]
  }

  let results = [] as Result[]
  const searchResults = await search(query.Search)

  if (searchResults.playlists) {
    results = results.concat(
      searchResults.playlists.items.slice(0, 5).map(item => buildPlaylistResult(item, { group: "Playlists", groupScore: 170, includeFollowAction: true }))
    )
  }

  if (searchResults.artists) {
    results = results.concat(
      searchResults.artists.items.slice(0, 5).map(item => buildArtistResult(item, { group: "Artists", groupScore: 150, includeFollowAction: true }))
    )
  }

  if (searchResults.tracks) {
    results = results.concat(
      searchResults.tracks.items.slice(0, 5).map(item => buildTrackResult(item as Track, { group: "Tracks", groupScore: 100 }))
    )
  }

  if (searchResults.albums) {
    results = results.concat(
      searchResults.albums.items.slice(0, 5).map(item => buildAlbumResult(item, { group: "Albums", groupScore: 90 }))
    )
  }

  return results
}

const toggle = async (): Promise<Result[]> => {
  const current = await getCurrentlyPlaying()
  if (current === null) {
    return []
  }

  return [buildToggleCommandResult(current.is_playing)]
}

const me = async (): Promise<Result[]> => {
  const current = await getCurrentUserInfo()

  let results = [] as Result[]

  const profile = await current.profile()
  results.push({
    Title: profile.display_name,
    Icon: {
      ImageType: "url",
      ImageData: profile.images.length > 0 ? profile.images[0].url : ""
    },
    Group: "User",
    GroupScore: 100,
    Preview: {
      PreviewType: "markdown",
      PreviewData: ``,
      PreviewProperties: {
        UserId: profile.id,
        Email: profile.email
      }
    }
  })

  //playlists
  const playlists = await current.playlists.playlists()
  const playlistResults = playlists.items.map(item => buildPlaylistResult(item, { group: "Playlists", groupScore: 90 }))
  results = results.concat(playlistResults)

  //artists
  const artists = await current.followedArtists()
  const artistResults = artists.artists.items.map(item => buildArtistResult(item, { group: "Artists", groupScore: 80, score: item.popularity }))
  results = results.concat(artistResults)

  //tracks
  const tracks = await current.tracks.savedTracks()
  const trackResults = tracks.items.map(item => buildTrackResult(item.track, { group: "Tracks", groupScore: 70 }))
  results = results.concat(trackResults)

  //albums
  const albums = await current.albums.savedAlbums()
  const albumResults = albums.items.map(item => buildAlbumResult(item.album, { group: "Albums", groupScore: 60 }))
  results = results.concat(albumResults)

  return results
}

// format duration in ms to mm:ss
const formatDuration = (ms: number): string => {
  const minutes = Math.floor(ms / 60000)
  const seconds = ((ms % 60000) / 1000).toFixed(0)
  return minutes + ":" + (parseInt(seconds) < 10 ? "0" : "") + seconds
}

const getPreviewForTrack = (track: Track): WoxPreview => {
  return {
    PreviewType: "markdown",
    PreviewData: `${track.album.images.length > 0 ? `![${track.album.name}](${track.album.images[0].url})` : ""}`,
    PreviewProperties: {
      Album: track.album.name,
      Duration: formatDuration(track.duration_ms),
      Release: track.album.release_date
    }
  }
}

const userQueue = async (): Promise<Result[]> => {
  const queue = await getUserQueue()
  return queue.queue.map(item => buildTrackResult(item as Track, { logPlay: true }))
}

export const plugin: Plugin = {
  init: async (ctx: Context, initParams: PluginInitParams) => {
    api = initParams.API
    await startRefreshTokenScheduler(api)

    await api.OnDeepLink(ctx, async (callbackCtx: Context, params: MapString) => {
      if (params.action === "spotify-auth") {
        await api.Log(callbackCtx, "Info", "spotify auth deeplink received")
        const code = params.code || ""
        if (code === "") {
          await api.Log(callbackCtx, "Error", "no code received")
          return
        }

        await updateAccessTokenByCode(code)
        await api.ShowApp(callbackCtx)
        await api.ChangeQuery(callbackCtx, { QueryType: "input", QueryText: "spotify " })
        return
      }

      await api.Log(callbackCtx, "Info", `unknown deeplink received, ${JSON.stringify(params)}`)
    })

    const token = await api.GetSetting(ctx, "access_token")
    if (token !== "") {
      const accessToken = JSON.parse(token) as AccessToken
      if (accessToken.access_token !== "") {
        await updateAccessToken(accessToken)
      }
    }

    await api.OnSettingChanged(ctx, async (settingCtx: Context, key: string) => {
      if (key === "clientId") {
        clearAccessToken()
        await api.SaveSetting(settingCtx, "access_token", "", false)
      }
    })

    await api.OnUnload(ctx, async (unloadCtx: Context) => {
      await api.Log(unloadCtx, "Info", "unloading plugin")
      stopRefreshTokenScheduler()
    })
  },

  query: async (ctx: Context, query: Query): Promise<Result[]> => {
    if (!isTokenValid() || query.Command == "auth") {
      return [
        {
          Title: "Authenticate",
          SubTitle: "select this to authenticate" + query.Search,
          Icon: defaultIcon,
          Actions: [
            {
              Name: "Auth",
              Icon: authImg,
              Action: async () => {
                await auth()
              }
            }
          ]
        }
      ]
    }

    if (query.Command === "devices") {
      return listDevices(ctx, query)
    }
    if (query.Command === "next") {
      return skipToNext()
    }
    if (query.Command == "prev") {
      return skipToPrev()
    }
    if (query.Command === "queue") {
      return userQueue()
    }
    if (query.Command === "recent") {
      return showRecent()
    }
    if (query.Command === "search") {
      return showSearch(ctx, query)
    }
    if (query.Command === "me") {
      return me()
    }
    if (query.Command === "toggle") {
      return toggle()
    }

    return playing()
  },

  restoreQueryResult: async (_ctx: Context, request: RestoreQueryResultRequest): Promise<Result | null> => {
    const kind = request.Data.kind
    if (kind === "command") {
      if (request.Data.command === "next") return buildNextCommandResult()
      if (request.Data.command === "prev") return buildPrevCommandResult()
      if (request.Data.command === "toggle") {
        if (!isTokenValid()) throw new Error("Spotify authentication required")
        const current = await getCurrentlyPlaying()
        return buildToggleCommandResult(current?.is_playing ?? false)
      }
      return null
    }

    if (kind === "now-playing") {
      if (!isTokenValid()) throw new Error("Spotify authentication required")
      const current = await getCurrentlyPlaying()
      if (!current || !current.item || current.item.type !== "track") {
        return null
      }
      return buildNowPlayingResult(current.item as Track, current.is_playing)
    }

    if (kind === "device") {
      if (!isTokenValid()) throw new Error("Spotify authentication required")
      const deviceId = request.Data.id
      if (!deviceId) return null
      const devices = await getDevices()
      const device = devices.devices.find(item => item.id === deviceId)
      if (!device) {
        throw new Error(`Spotify device unavailable: ${deviceId}`)
      }
      return buildDeviceResult(device)
    }

    if (kind === "track" || kind === "album" || kind === "artist" || kind === "playlist") {
      const uri = request.Data.uri
      if (!uri) return null
      const actions: Result["Actions"] = [
        {
          Name: "Play",
          Icon: resumeOrPlayImg,
          Action: async () => {
            await play(uri)
          }
        }
      ]
      if (kind === "playlist" && request.Data.id) {
        const playlistId = request.Data.id
        actions.push({
          Name: "Follow",
          Icon: followOrLoveImg,
          Action: async () => {
            const user = await getCurrentUserInfo()
            await user.playlists.follow(playlistId)
          }
        })
      } else if (kind === "artist" && request.Data.id) {
        const artistId = request.Data.id
        actions.push({
          Name: "Follow",
          Icon: followOrLoveImg,
          Action: async () => {
            const user = await getCurrentUserInfo()
            await user.followArtistsOrUsers([artistId], "artist")
          }
        })
      }
      return {
        IdentityKey: request.IdentityKey,
        Title: request.Title,
        SubTitle: request.SubTitle,
        Icon: request.Icon,
        Restore: {
          Dynamic: false,
          Data: request.Data
        },
        Actions: actions
      }
    }

    return null
  }
}
