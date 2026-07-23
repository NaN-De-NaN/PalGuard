import type { JSX } from 'react'
import { useEffect, useState } from 'react'

type Language = 'ja' | 'en'

type ContainmentCopy = {
  languageButton: string
  eyebrow: string
  title: string
  summary: string
  noAccessTitle: string
  noAccess: string
  disabledTitle: string
  disabledFeatures: string[]
  foundation: string
  importantTitle: string
  important: string
  versionLabel: string
}

const copy: Record<Language, ContainmentCopy> = {
  ja: {
    languageButton: 'English',
    eyebrow: 'PalGuard 緊急安全モード',
    title: '安全のため、機能を停止しています',
    summary: 'PalGuard v1.2.1 のすべてのファイル変更機能は無効化されています。',
    noAccessTitle: 'Palworldのデータにはアクセスしません',
    noAccess:
      'この画面はPalworldのインストール先、MOD、PAK、ログ、セーブデータ、設定ファイルにアクセスしません。',
    disabledTitle: '無効化された機能',
    disabledFeatures: [
      'MODの有効化・無効化',
      'ロード順の変更',
      'UE4SS mods.txtの操作',
      'PAK競合スキャン',
      'Conflict / Winner表示',
      'MOD・ログ・ファイルスキャン',
      '更新確認・自動更新'
    ],
    foundation: 'より安全な基盤を開発中です。',
    importantTitle: '重要',
    important: 'v1.2.1を使ってファイルを変更しないでください。',
    versionLabel: '現在のバージョン'
  },
  en: {
    languageButton: '日本語',
    eyebrow: 'PalGuard Emergency Safety Mode',
    title: 'Features are paused for your safety',
    summary: 'All v1.2.1 file-modifying features are disabled.',
    noAccessTitle: 'No access to Palworld data',
    noAccess:
      'This screen does not access the Palworld installation, MODs, PAKs, logs, save data, or configuration files.',
    disabledTitle: 'Disabled features',
    disabledFeatures: [
      'MOD enable / disable',
      'Load-order changes',
      'UE4SS mods.txt operations',
      'PAK conflict scans',
      'Conflict / Winner display',
      'MOD, log, and file scans',
      'Update checks and automatic updates'
    ],
    foundation: 'A safer foundation is under development.',
    importantTitle: 'Important',
    important: 'Do not use v1.2.1 to modify files.',
    versionLabel: 'Current version'
  }
}

function getInitialLanguage(): Language {
  return typeof navigator !== 'undefined' && navigator.language.toLowerCase().startsWith('ja')
    ? 'ja'
    : 'en'
}

export function EmergencyContainment(): JSX.Element {
  const [language, setLanguage] = useState<Language>(getInitialLanguage)
  const text = copy[language]

  useEffect(() => {
    document.documentElement.lang = language
  }, [language])

  return (
    <main
      className="min-h-screen bg-slate-950 px-6 py-8 text-slate-100 sm:px-10"
      aria-labelledby="containment-title"
    >
      <div className="mx-auto flex min-h-[calc(100vh-4rem)] max-w-4xl flex-col justify-center gap-8">
        <header className="flex items-start justify-between gap-6">
          <div>
            <p className="mb-3 text-sm font-semibold uppercase tracking-[0.24em] text-amber-300">
              {text.eyebrow}
            </p>
            <p className="text-sm text-slate-400">
              PalGuard {text.versionLabel}: v{__APP_VERSION__}
            </p>
          </div>
          <button
            type="button"
            className="rounded border border-slate-600 px-4 py-2 text-sm font-semibold text-slate-200 transition hover:border-amber-300 hover:text-amber-200 focus:outline-none focus:ring-2 focus:ring-amber-300"
            onClick={() => setLanguage(language === 'ja' ? 'en' : 'ja')}
          >
            {text.languageButton}
          </button>
        </header>

        <section className="rounded-2xl border border-amber-400/40 bg-slate-900/90 p-7 shadow-2xl shadow-black/30 sm:p-10">
          <div className="mb-8 flex items-start gap-4">
            <div
              className="mt-1 flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-amber-400/15 text-xl text-amber-300"
              aria-hidden="true"
            >
              !
            </div>
            <div>
              <h1
                id="containment-title"
                className="text-3xl font-bold tracking-tight text-white sm:text-4xl"
              >
                {text.title}
              </h1>
              <p className="mt-4 text-lg leading-8 text-slate-200">{text.summary}</p>
            </div>
          </div>

          <div className="grid gap-6 md:grid-cols-2">
            <section className="rounded-xl border border-slate-700 bg-slate-950/60 p-5">
              <h2 className="text-lg font-semibold text-white">{text.noAccessTitle}</h2>
              <p className="mt-3 leading-7 text-slate-300">{text.noAccess}</p>
            </section>

            <section className="rounded-xl border border-slate-700 bg-slate-950/60 p-5">
              <h2 className="text-lg font-semibold text-white">{text.disabledTitle}</h2>
              <ul className="mt-3 list-disc space-y-2 pl-5 leading-6 text-slate-300">
                {text.disabledFeatures.map((feature) => (
                  <li key={feature}>{feature}</li>
                ))}
              </ul>
            </section>
          </div>

          <p className="mt-8 text-center text-base font-semibold text-emerald-300">
            {text.foundation}
          </p>

          <aside
            className="mt-6 rounded-xl border border-red-400/50 bg-red-950/30 p-5"
            aria-label={text.importantTitle}
          >
            <h2 className="font-bold uppercase tracking-wide text-red-200">
              {text.importantTitle}
            </h2>
            <p className="mt-2 text-red-100">{text.important}</p>
          </aside>
        </section>
      </div>
    </main>
  )
}
