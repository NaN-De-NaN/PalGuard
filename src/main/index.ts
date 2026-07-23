import { app, BrowserWindow, session } from 'electron'
import { is } from '@electron-toolkit/utils'

function getDevelopmentRendererUrl(): string | undefined {
  if (!is.dev) return undefined

  const candidate = process.env['ELECTRON_RENDERER_URL']
  if (!candidate) return undefined

  try {
    const url = new URL(candidate)
    const localHosts = new Set(['localhost', '127.0.0.1', '::1'])
    if (url.protocol !== 'http:' || !localHosts.has(url.hostname)) return undefined
    return candidate
  } catch {
    return undefined
  }
}

function isAllowedNavigation(
  url: string,
  currentTopLevelUrl: string,
  rendererDevUrl: string | undefined
): boolean {
  if (url.startsWith('file://')) return currentTopLevelUrl.startsWith('file://')
  const referenceUrl = currentTopLevelUrl || rendererDevUrl
  if (!referenceUrl) return false

  try {
    return new URL(url).origin === new URL(referenceUrl).origin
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

  mainWindow.webContents.on('will-navigate', (event, url) => {
    if (!isAllowedNavigation(url, mainWindow.webContents.getURL(), rendererDevUrl)) {
      event.preventDefault()
    }
  })

  mainWindow.webContents.on('will-attach-webview', (event) => {
    event.preventDefault()
  })

  if (rendererDevUrl) {
    void mainWindow.loadURL(rendererDevUrl)
  } else {
    void mainWindow.loadFile(`${__dirname}/../renderer/index.html`)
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
