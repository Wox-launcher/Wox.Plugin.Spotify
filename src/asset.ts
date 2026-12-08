import { WoxImage } from "@wox-launcher/wox-plugin"

const createSvgImage = (svg: string): WoxImage => {
  return {
    ImageType: "svg",
    ImageData: svg
  }
}

export const pauseImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><defs><mask id="ipTPauseOne0"><g fill="none" stroke="#fff" stroke-linejoin="round" stroke-width="4"><path fill="#555" d="M24 44c11.046 0 20-8.954 20-20S35.046 4 24 4S4 12.954 4 24s8.954 20 20 20Z"/><path stroke-linecap="round" d="M19 18v12m10-12v12"/></g></mask></defs><path fill="#f33939" d="M0 0h48v48H0z" mask="url(#ipTPauseOne0)"/></svg>`)
export const nextImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 32 32"><path fill="#06ac11" d="m16 8l-1.43 1.393L20.15 15H8v2h12.15l-5.58 5.573L16 24l8-8z"/><path fill="#06ac11" d="M16 30a14 14 0 1 1 14-14a14.016 14.016 0 0 1-14 14m0-26a12 12 0 1 0 12 12A12.014 12.014 0 0 0 16 4"/></svg>`)
export const previousImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 32 32"><path fill="#06ac11" d="m16 8l1.43 1.393L11.85 15H24v2H11.85l5.58 5.573L16 24l-8-8z"/><path fill="#06ac11" d="M16 30a14 14 0 1 1 14-14a14.016 14.016 0 0 1-14 14m0-26a12 12 0 1 0 12 12A12.014 12.014 0 0 0 16 4"/></svg>`)
export const resumeOrPlayImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24"><path fill="#06ac11" d="M6 18V6h2v12zm4 0l10-6l-10-6z"/></svg>`)
export const followOrLoveImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path fill="#f44336" d="M34 9c-4.2 0-7.9 2.1-10 5.4C21.9 11.1 18.2 9 14 9C7.4 9 2 14.4 2 21c0 11.9 22 24 22 24s22-12 22-24c0-6.6-5.4-12-12-12"/></svg>`)
export const authImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M24.393 26.472L29.01 41.21l-.732 1.29l-5-2.515l-4.047-14.158"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M24.393 26.472c-6.605.37-12.467-3.46-11.261-11.166"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="M9.675 19.277a7.41 7.41 0 1 1 11.133-5.334"/><path fill="none" stroke="#06ac11" stroke-linecap="round" stroke-linejoin="round" d="m29.337 19.411l12.554 11.947l.05 2.497l-5.634.03l-10.95-10.738m-.013.005a7.112 7.112 0 0 1-9.601-6.661h0a7.11 7.11 0 0 1 7.11-7.111h0a7.11 7.11 0 0 1 7.112 7.11h0a7.1 7.1 0 0 1-.623 2.91"/></svg>`)
export const activateImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 20 20"><path fill="#06ac11" d="M10 2a.5.5 0 0 1 .5.5v15a.5.5 0 0 1-1 0v-15A.5.5 0 0 1 10 2m3.5 3a.5.5 0 0 1 .5.5v9a.5.5 0 0 1-1 0v-9a.5.5 0 0 1 .5-.5M7 5.5a.5.5 0 0 0-1 0v9a.5.5 0 0 0 1 0zM16.5 8a.5.5 0 0 1 .5.5v3a.5.5 0 0 1-1 0v-3a.5.5 0 0 1 .5-.5M4 8.5a.5.5 0 0 0-1 0v3a.5.5 0 0 0 1 0z"/></svg>`)
export const playingImg = createSvgImage(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#22c55e"/><path fill="#fff" d="M10 7v8.55A3.5 3.5 0 1 0 12 18V9h4V7z"/></svg>`)
