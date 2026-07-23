import { app, BrowserWindow, session } from 'electron'
import { is } from '@electron-toolkit/utils'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const HTTP_PROTOCOLS = new Set(['http:', 'https:'])
const LOOPBACK_HOSTS = new Set(['localhost', '127.0.0.1', '::1'])

function isLoopbackHost(hostname: string): boolean {
  return LOOPBACK_HOSTS.has(hostname.toLowerCase().replace(/^\[|\]$/g, ''))
}

function getDevelopmentRendererUrl(): string | undefined {
  if (!is.dev) return undefined

  const candidate = process.env['ELECTRON_RENDERER_URL']
  if (!candidate) return undefined

  try {
    const url = new URL(candidate)
    if (
      !HTTP_PROTOCOLS.has(url.protocol) ||
      !isLoopbackHost(url.hostname) ||
      url.username !== '' ||
      url.password !== ''
    ) {
      return undefined
    }
    return url.href
  } catch {
    return undefined
  }
}

function isAllowedNavigation(
  targetUrl: string,
  allowedDevelopmentOrigin: string | undefined,
  allowedProductionUrl: string
): boolean {
  try {
    const target = new URL(targetUrl)

    if (allowedDevelopmentOrigin) {
      if (
        !HTTP_PROTOCOLS.has(target.protocol) ||
        !isLoopbackHost(target.hostname) ||
        target.username !== '' ||
        target.password !== ''
      ) {
        return false
      }
      return target.origin === allowedDevelopmentOrigin
    }

    const production = new URL(allowedProductionUrl)
    if (
      production.protocol !== 'file:' ||
      production.hostname !== '' ||
      production.username !== '' ||
      production.password !== '' ||
      production.port !== '' ||
      target.protocol !== 'file:' ||
      target.hostname !== '' ||
      target.username !== '' ||
      target.password !== '' ||
      target.port !== ''
    ) {
      return false
    }

    // URL parsing normalizes file://localhost/... to file:///..., so reject
    // every non-empty file authority before comparing the normalized URL.
    if (/^file:\/\/[^/?#]+/i.test(targetUrl.trim())) return false

    target.hash = ''
    return target.href === production.href
  } catch {
    return false
  }
}

function createWindow(): void {
  const mainWindow = new BrowserWindow({
    title: 'PalGuard',
    width: 1200,
    height: 768,
    show: false,
    autoHideMenuBar: true,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      webSecurity: true,
      webviewTag: false
    }
  })

  mainWindow.on('ready-to-show', () => {
    mainWindow.show()
  })

  mainWindow.webContents.setWindowOpenHandler(() => {
    return { action: 'deny' }
  })

  const rendererDevUrl = getDevelopmentRendererUrl()
  const rendererHtmlPath = join(__dirname, '../renderer/index.html')
  const rendererFileUrl = pathToFileURL(rendererHtmlPath).href
  const allowedDevelopmentOrigin = rendererDevUrl ? new URL(rendererDevUrl).origin : undefined

  mainWindow.webContents.on('will-navigate', (event, url) => {
    if (!isAllowedNavigation(url, allowedDevelopmentOrigin, rendererFileUrl)) {
      event.preventDefault()
    }
  })

  mainWindow.webContents.on('will-attach-webview', (event) => {
    event.preventDefault()
  })

  if (rendererDevUrl) {
    void mainWindow.loadURL(rendererDevUrl)
  } else {
    void mainWindow.loadFile(rendererHtmlPath)
  }
}

// This method will be called when Electron has finished
// initialization and is ready to create browser windows.
// Some APIs can only be used after this event occurs.
app.whenReady().then(() => {
  session.defaultSession.setPermissionRequestHandler((_webContents, _permission, callback) => {
    callback(false)
  })
  session.defaultSession.setPermissionCheckHandler(() => false)

  createWindow()

  app.on('activate', function () {
    // On macOS it's common to re-create a window in the app when the
    // dock icon is clicked and there are no other windows open.
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
})

// Quit when all windows are closed, except on macOS. There, it's common
// for applications and their menu bar to stay active until the user quits
// explicitly with Cmd + Q.
app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit()
  }
})

// In this file you can include the rest of your app's specific main process
// code. You can also put them in separate files and require them here.
