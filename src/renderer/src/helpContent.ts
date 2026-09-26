/**
 * Beginner help text shown by the in-app `?` buttons.
 *
 * Presentation only: nothing here grants or describes new authority. Each
 * topic mirrors a section of docs/PALGUARD_USER_MANUAL.html so the app and the
 * manual never explain the same word differently.
 */
export type HelpTopicId =
  | 'scan'
  | 'status'
  | 'managed'
  | 'manualPak'
  | 'logicMod'
  | 'ue4ss'
  | 'luaNative'
  | 'loadOrder'
  | 'wholeMod'
  | 'profile'
  | 'workshop'
  | 'dedicatedServer'
  | 'activeModList'
  | 'preview'
  | 'approval'
  | 'backup'
  | 'recovery'
  | 'blocked'

export type HelpTopic = {
  readonly title: string
  readonly what: string
  readonly when: string
  readonly does: string
  readonly doesNot: string
  readonly manualSection: string
}

export const HELP_TOPICS: Readonly<Record<HelpTopicId, HelpTopic>> = {
  scan: {
    title: 'スキャン',
    what: '選んだPalworldフォルダーの中を読み取り、MODらしいファイルや前提ツールを一覧にします。',
    when: '最初に1回、MODを入れ替えた後、PalGuardで変更を実行した後に使います。',
    does: 'ファイルの場所・種類・状態を読み取り、確認が必要な点をまとめます。',
    doesNot: 'スキャンではファイルを一切変更しません。セーブデータも読み書きしません。',
    manualSection: '1. 最初の使い方'
  },
  status: {
    title: '状態表示の見方',
    what: 'PalGuardが見つけたものの「確かさ」と「操作できるか」を表すラベルです。',
    when: '結果の色やラベルの意味が分からないときに見てください。',
    does: '確認済み・情報・要確認・操作可能・停止中・未確認を、記号と文字で区別して表示します。',
    doesNot: '「未確認」や「判断できない」ものを「問題なし」として扱うことはありません。',
    manualSection: '4. 状態表示の意味'
  },
  managed: {
    title: '管理済み / 管理外',
    what: '「管理済み」はPalGuard自身がインストールした記録が残っているファイルです。それ以外は「管理外」です。',
    when: '更新やアンインストールのボタンが出ない理由を知りたいときに関係します。',
    does: '管理済みのファイルだけ、更新・アンインストールを提案します。',
    doesNot: 'ファイル名が似ている、同じ場所にある、といった理由だけで「管理済み」にはしません。管理外のファイルを勝手に削除・移動しません。',
    manualSection: '4. 状態表示の意味'
  },
  manualPak: {
    title: 'Manual PAK',
    what: 'Pal\\Content\\Paks フォルダーに直接置く .pak ファイルのMODです。',
    when: 'PAKを1件または複数まとめて入れる・有効化/無効化する・PalGuardで入れたものを外すときに使います。',
    does: '有効/無効はファイル名の末尾（.pak ↔ .pak.disabled）の切り替えで行います。変更前に必ずPreviewと承認を求めます。',
    doesNot: 'PalGuardが入れていないPAKはアンインストールしません。同名ファイルの上書きもしません。',
    manualSection: '3. MODの種類'
  },
  logicMod: {
    title: 'LogicMod PAK',
    what: 'Pal\\Content\\Paks\\LogicMods に置く .pak ファイルのMODです。多くはUE4SSなどと組み合わせて動きます。',
    when: '1件ずつインストール・有効化/無効化・更新・アンインストールするときに使います。',
    does: '操作ごとにPreviewを作り、承認後にバックアップしてから実行し、結果を検証します。',
    doesNot: 'PalGuardが入れていないLogicModの更新・アンインストールはしません。',
    manualSection: '3. MODの種類'
  },
  ue4ss: {
    title: 'UE4SS',
    what: 'Lua MODやネイティブ（C++）MODを読み込むためのMODローダーです。',
    when: 'Lua/ネイティブMODを使う場合や、PalSchemaが必要なUE4SSのバージョンを確認したいときに関係します。',
    does: '配置場所とバージョンの根拠を読み取り、更新のPreviewを表示します。',
    doesNot: '配置候補が複数ある・根拠が足りないときは、どれが正しいかを推測せず操作を止めます。',
    manualSection: '11. UE4SSと読み込み順'
  },
  luaNative: {
    title: 'Lua MOD / ネイティブMOD',
    what: 'UE4SSのModsフォルダーに入るMODです。Luaはスクリプト、ネイティブはDLLで動きます。',
    when: '「MOD全体」として登録したMODをまとめて有効化/無効化するときに関係します。',
    does: 'UE4SSの mods.txt の該当行（1 = 有効 / 0 = 無効）だけを書き換えます。',
    doesNot: 'Lua/ネイティブのファイル自体はインストール・更新・移動・削除しません。',
    manualSection: '3. MODの種類'
  },
  loadOrder: {
    title: '読み込み順（Load Order）',
    what: 'MODを読み込む順番です。UE4SSは mods.txt の上から順に読み込みます。',
    when: 'UE4SS MODの順番を入れ替えたいときに使います。',
    does: 'mods.txt が1つに確定でき、最後の起動記録（UE4SS.log）で裏付けられた場合だけ、選んだ順番をPreview → 承認で反映します。',
    doesNot: 'PAKの優先順位やサーバーのActiveModListの並べ替えはできません。競合の「勝者」も自動では決めません。',
    manualSection: '11. UE4SSと読み込み順'
  },
  wholeMod: {
    title: 'MOD全体（Whole-MOD）',
    what: 'LogicMod PAKと、それに付属するLua/ネイティブMODを「1つのMOD」としてまとめて扱う登録です。',
    when: 'PAKとLua/ネイティブ部分を一緒に有効化/無効化したいときに使います。',
    does: 'あなたが選んだ構成だけを記録し、PAKの切り替えとmods.txtの該当行をまとめてPreview → 承認で変更します。',
    doesNot: '名前が似ているだけで同じMODと断定しません。登録してもLua/ネイティブのファイルは移動・削除しません。内容が変わると「要再確認」で止まります。',
    manualSection: '8. MOD全体（Whole-MOD）'
  },
  profile: {
    title: 'プロファイル',
    what: '「どのPAKを有効/無効にしたいか」を名前を付けて保存した記録です。MODファイルそのものではありません。',
    when: '遊び方ごとにMODの組み合わせを切り替えたいときに使います。',
    does: '保存した状態と今の状態の差分・必要な操作・バックアップ対象をPreviewします。',
    doesNot: 'プロファイルの保存・Previewだけではファイルは変わりません。読み込み順の変更は1.0では未対応です。',
    manualSection: '9. プロファイル'
  },
  workshop: {
    title: 'Steam Workshop',
    what: 'Steamで購読して入れるMODです。ファイルはSteamが管理します。',
    when: 'インストール済みのファイルがどのWorkshopアイテム由来か、目安を知りたいときに使います。',
    does: 'Workshopフォルダーを読み取り、対応する候補を表示します。公式のアイテムページを開けます。',
    doesNot: '購読・購読解除・変更・削除は一切しません（ユーザー操作のみ）。購読状態も読み取れません。',
    manualSection: '10. Steam Workshop'
  },
  dedicatedServer: {
    title: '専用サーバー',
    what: 'Windows版Palworld専用サーバー（PalServer）のMOD設定を確認・変更する画面です。',
    when: '自分で専用サーバーを運用している人向けです。使っていなければ不要です。',
    does: 'サーバーのMOD一覧を読み取り、ActiveModListへの追加/削除を1件ずつPreview → 承認で行います。',
    doesNot: 'サーバーの起動・停止・再起動、Workshopファイルの削除、セーブデータへのアクセスはしません。',
    manualSection: '12. 専用サーバー'
  },
  activeModList: {
    title: 'ActiveModList',
    what: 'サーバーの Mods\\PalModSettings.ini にある「有効にするMODの一覧」です。',
    when: '専用サーバーでMODを有効/無効にするときに変わります。',
    does: '1行分の追加または削除だけを行い、変更前にバックアップします。反映にはサーバーの再起動が必要です。',
    doesNot: '一覧の並べ替えや、MODファイル本体の削除はしません。',
    manualSection: '12. 専用サーバー'
  },
  preview: {
    title: 'Preview（変更内容の確認）',
    what: '実行したら何が変わるかを、実行前に表示する確認画面です。',
    when: '変更系の操作では必ず最初にPreviewを作ります。',
    does: '対象ファイル・変更内容・バックアップ対象・実行できない理由を表示します。',
    doesNot: 'Previewの時点では、まだ何も変更しません。',
    manualSection: '5. Previewとは'
  },
  approval: {
    title: '承認して実行',
    what: 'Previewで見た内容に同意して、実際に変更するボタンです。',
    when: 'Previewの対象・変更内容・バックアップ対象を確認し、Palworld（またはサーバー）を終了してから押します。',
    does: 'バックアップ → 変更 → 検証の順に実行します。失敗したらバックアップから元に戻します。',
    doesNot: 'Preview後に対象が変わっていたら実行せず止まります。Previewに無いファイルは変更しません。',
    manualSection: '6. 承認と実行'
  },
  backup: {
    title: 'バックアップ',
    what: '変更前のファイルの控えです。PalGuardのアプリ用フォルダーに保存されます。',
    when: 'PalGuardが変更を実行するたびに、変更前に自動で作られます。',
    does: '控えが正しく取れたか（サイズとSHA-256）を確認してから変更します。控えは自動削除しません。',
    doesNot: 'セーブデータやPalworld全体のバックアップではありません。',
    manualSection: '7. バックアップ・元に戻す・復旧'
  },
  recovery: {
    title: '復旧（Recovery）',
    what: '変更の途中で中断した操作を、安全な状態に戻すための入口です。',
    when: '「未完了」「復旧が必要」と表示されたときに使います。',
    does: '記録（ジャーナル）とバックアップを使い、変更前または変更後のどちらかに確定させます。',
    doesNot: '復旧が終わるまで、他の変更操作は止めたままにします。記録が読めない場合は推測で直しません。',
    manualSection: '7. バックアップ・元に戻す・復旧'
  },
  blocked: {
    title: '停止中（BLOCKED）',
    what: '安全に進められる根拠がそろわないため、PalGuardが操作を止めている状態です。',
    when: 'ボタンが出ない、または「実行できません」と表示されたときです。',
    does: '止めた理由を表示します（技術詳細にコードもあります）。',
    doesNot: '故障とは限りません。PalGuardは「分からない」状態で推測して変更することはしません。',
    manualSection: '13. よくあるメッセージ'
  }
}
