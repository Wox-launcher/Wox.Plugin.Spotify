import type { Context, MapString, PluginInitParams, PublicAPI, Query, WoxImage } from "@wox-launcher/wox-plugin"
import { readFileSync } from "fs"
import path from "path"
import { plugin } from "../index"
import {
  clearAccessToken,
  getCurrentlyPlaying,
  getDevices,
  getUserQueue,
  isTokenValid,
  next,
  play,
  search,
  startRefreshTokenScheduler,
  updateAccessTokenByCode
} from "../spotify"

jest.mock("@wox-launcher/wox-plugin", () => ({
  NewContext: () => {
    const values: Record<string, string> = {}
    return {
      Values: values,
      Get: (key: string) => values[key],
      Set: (key: string, value: string) => {
        values[key] = value
      },
      Exists: (key: string) => Object.prototype.hasOwnProperty.call(values, key)
    }
  }
}))

jest.mock("../spotify", () => ({
  activateDevice: jest.fn(),
  auth: jest.fn(),
  getCurrentUserInfo: jest.fn(),
  getCurrentlyPlaying: jest.fn(),
  getDevices: jest.fn(),
  getRecentlyPlayed: jest.fn(),
  getUserQueue: jest.fn(),
  isTokenValid: jest.fn(),
  next: jest.fn(),
  pause: jest.fn(),
  play: jest.fn(),
  previous: jest.fn(),
  resume: jest.fn(),
  search: jest.fn(),
  startRefreshTokenScheduler: jest.fn().mockResolvedValue(undefined),
  stopRefreshTokenScheduler: jest.fn(),
  clearAccessToken: jest.fn(),
  updateAccessToken: jest.fn().mockResolvedValue(undefined),
  updateAccessTokenByCode: jest.fn().mockResolvedValue(undefined)
}))

type DeepLinkCallback = (ctx: Context, params: MapString) => Promise<void> | void

const makeContext = (values: MapString = {}): Context => ({
  Values: values,
  Get: (key: string) => values[key],
  Set: (key: string, value: string) => {
    values[key] = value
  },
  Exists: (key: string) => Object.prototype.hasOwnProperty.call(values, key)
})

const makeAPI = () => {
  const api = {
    OnDeepLink: jest.fn().mockResolvedValue(undefined),
    GetSetting: jest.fn().mockResolvedValue(""),
    Log: jest.fn().mockResolvedValue(undefined),
    ShowApp: jest.fn().mockResolvedValue(undefined),
    ChangeQuery: jest.fn().mockResolvedValue(undefined),
    SaveSetting: jest.fn().mockResolvedValue(undefined),
    OnSettingChanged: jest.fn().mockResolvedValue(undefined),
    OnUnload: jest.fn().mockResolvedValue(undefined)
  }

  return api as typeof api & PublicAPI
}

test("handles Spotify auth deeplink arguments from the host callback", async () => {
  const api = makeAPI()
  const initParams: PluginInitParams = { API: api, PluginDirectory: "/tmp/plugin" }

  await plugin.init(makeContext({ traceId: "init-trace" }), initParams)
  const callback = api.OnDeepLink.mock.calls[0][1] as DeepLinkCallback

  await callback(makeContext({ traceId: "deeplink-trace" }), { action: "spotify-auth", code: "auth-code" })

  expect(startRefreshTokenScheduler).toHaveBeenCalledWith(api)
  expect(updateAccessTokenByCode).toHaveBeenCalledWith("auth-code")
  expect(api.ShowApp).toHaveBeenCalled()
  expect(api.ChangeQuery).toHaveBeenCalledWith(expect.anything(), { QueryType: "input", QueryText: "spotify " })
})

test("requires Spotify client ID before any query", () => {
  const metadata = JSON.parse(readFileSync(path.join(__dirname, "../../plugin.json"), "utf8"))

  expect(metadata.MinWoxVersion).toBe("2.5.2")
  expect(metadata.QueryRequirements).toEqual({
    AnyQuery: [
      {
        SettingKey: "clientId",
        Validators: [{ Type: "not_empty" }],
        Message: "Spotify Client ID is required. Create a Spotify app and paste its Client ID in this plugin's settings."
      }
    ]
  })
})

test("clears stored token when Spotify client ID changes", async () => {
  const api = makeAPI()
  const initParams: PluginInitParams = { API: api, PluginDirectory: "/tmp/plugin" }

  await plugin.init(makeContext({ traceId: "init-trace" }), initParams)
  const callback = api.OnSettingChanged.mock.calls[0][1] as (ctx: Context, key: string, value: string) => Promise<void>

  await callback(makeContext({ traceId: "setting-trace" }), "clientId", "new-client-id")

  expect(clearAccessToken).toHaveBeenCalled()
  expect(api.SaveSetting).toHaveBeenCalledWith(expect.anything(), "access_token", "", false)
})

test("marks durable items restorable and omits auth and search prompts", async () => {
  const ctx = makeContext()
  const emptyQuery = { Command: "", Search: "", RawQuery: "spotify " } as Query

  ;(isTokenValid as jest.Mock).mockReturnValue(false)
  const authResults = await plugin.query(ctx, emptyQuery)
  expect(Array.isArray(authResults)).toBe(true)
  if (!Array.isArray(authResults)) throw new Error("Expected Result[]")
  expect(authResults[0].Title).toBe("Authenticate")
  expect(authResults[0].Restore).toBeUndefined()

  ;(isTokenValid as jest.Mock).mockReturnValue(true)
  const promptResults = await plugin.query(ctx, { Command: "search", Search: "", RawQuery: "spotify search " } as Query)
  if (!Array.isArray(promptResults)) throw new Error("Expected Result[]")
  expect(promptResults[0].Title).toBe("Search")
  expect(promptResults[0].Restore).toBeUndefined()

  const nextResults = await plugin.query(ctx, { Command: "next", Search: "", RawQuery: "spotify next" } as Query)
  if (!Array.isArray(nextResults)) throw new Error("Expected Result[]")
  expect(nextResults[0].IdentityKey).toBe("spotify:command:next")
  expect(nextResults[0].Restore).toEqual({ Dynamic: false, Data: { kind: "command", command: "next" } })

  ;(getCurrentlyPlaying as jest.Mock).mockResolvedValue({
    is_playing: true,
    item: {
      id: "t1",
      name: "Song",
      uri: "spotify:track:t1",
      type: "track",
      duration_ms: 180000,
      artists: [{ name: "Artist" }],
      album: { name: "Album", release_date: "2024-01-01", images: [] }
    }
  })
  ;(getUserQueue as jest.Mock).mockResolvedValue({ queue: [] })
  const playingResults = await plugin.query(ctx, emptyQuery)
  if (!Array.isArray(playingResults)) throw new Error("Expected Result[]")
  expect(playingResults[0].IdentityKey).toBe("spotify:now-playing")
  expect(playingResults[0].Restore).toEqual({ Dynamic: true, Data: { kind: "now-playing" } })

  ;(search as jest.Mock).mockResolvedValue({
    tracks: {
      items: [
        {
          id: "t2",
          name: "Track 2",
          uri: "spotify:track:t2",
          duration_ms: 120000,
          artists: [{ name: "Artist 2" }],
          album: { name: "Album 2", release_date: "2024-01-01", images: [] }
        }
      ]
    }
  })
  const searchResults = await plugin.query(ctx, { Command: "search", Search: "track", RawQuery: "spotify search track" } as Query)
  if (!Array.isArray(searchResults)) throw new Error("Expected Result[]")
  expect(searchResults[0].IdentityKey).toBe("spotify:track:t2")
  expect(searchResults[0].Restore).toEqual({ Dynamic: false, Data: { kind: "track", id: "t2", uri: "spotify:track:t2" } })
})

test("restores static, dynamic, and missing Spotify items", async () => {
  const ctx = makeContext()
  const icon = { ImageType: "relative", ImageData: "images/app.png" } as WoxImage
  const env = {} as Query["Env"]
  if (!plugin.restoreQueryResult) throw new Error("Expected restoreQueryResult")

  const restoredNext = await plugin.restoreQueryResult(ctx, {
    IdentityKey: "spotify:command:next",
    Data: { kind: "command", command: "next" },
    Title: "Skip to next",
    SubTitle: "",
    Icon: icon,
    Env: env
  })
  expect(restoredNext?.Title).toBe("Skip to next")
  const nextAction = restoredNext?.Actions?.[0]
  if (!nextAction || nextAction.Type === "form") throw new Error("Expected execute action")
  await nextAction.Action(ctx, { ResultId: "1", ResultActionId: "1", ContextData: {} })
  expect(next).toHaveBeenCalled()

  const restoredTrack = await plugin.restoreQueryResult(ctx, {
    IdentityKey: "spotify:track:t2",
    Data: { kind: "track", id: "t2", uri: "spotify:track:t2" },
    Title: "Track 2",
    SubTitle: "by Artist 2",
    Icon: icon,
    Env: env
  })
  expect(restoredTrack?.Title).toBe("Track 2")
  const playAction = restoredTrack?.Actions?.[0]
  if (!playAction || playAction.Type === "form") throw new Error("Expected execute action")
  await playAction.Action(ctx, { ResultId: "1", ResultActionId: "1", ContextData: {} })
  expect(play).toHaveBeenCalledWith("spotify:track:t2")

  ;(isTokenValid as jest.Mock).mockReturnValue(false)
  await expect(
    plugin.restoreQueryResult(ctx, {
      IdentityKey: "spotify:now-playing",
      Data: { kind: "now-playing" },
      Title: "Song",
      SubTitle: "",
      Icon: icon,
      Env: env
    })
  ).rejects.toThrow("Spotify authentication required")

  ;(isTokenValid as jest.Mock).mockReturnValue(true)
  ;(getCurrentlyPlaying as jest.Mock).mockResolvedValue(null)
  expect(
    await plugin.restoreQueryResult(ctx, {
      IdentityKey: "spotify:now-playing",
      Data: { kind: "now-playing" },
      Title: "Song",
      SubTitle: "",
      Icon: icon,
      Env: env
    })
  ).toBeNull()

  ;(getDevices as jest.Mock).mockResolvedValue({ devices: [{ id: "d1", name: "Speaker", type: "Speaker", is_active: true }] })
  const restoredDevice = await plugin.restoreQueryResult(ctx, {
    IdentityKey: "spotify:device:d1",
    Data: { kind: "device", id: "d1" },
    Title: "Speaker",
    SubTitle: "Speaker",
    Icon: icon,
    Env: env
  })
  expect(restoredDevice?.Title).toBe("Speaker - Active")
})
