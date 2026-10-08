# PalGuard（日本語ガイド）

PalGuard は、パルワールド（Steam版・Windows）のMOD環境を **安全に** 診断・管理するデスクトップツールです。
変更は必ず「Preview → あなたの承認 → バックアップ → 実行 → 検証」の順で行い、失敗したら自動で元に戻します。
**セーブデータは絶対に変更しません。**

> PalGuard 1.0 は新しい Tauri 版です。以前の Electron 版（v1.1.1 / v1.2.1）は安全上の理由で配布を撤回しています。旧版は使わないでください。

## できること（1.0）

- **スキャンと診断**: Manual PAK / LogicMod / UE4SS / Lua / PalSchema / Workshop を読み取り専用で検出し、「確認済み / 要確認 / 未確認」で表示します。
- **Manual PAK の管理**: インストール（1件・複数件）、有効化 / 無効化（1件・複数件）、PalGuardでインストールしたPAKのアンインストール。
- **LogicMod PAK の管理**: インストール、有効化 / 無効化、PalGuard管理PAKの更新・アンインストール。
- **MOD全体（bundle）の管理**: LogicMod PAK と同名の Lua / ネイティブ候補を、あなたが選んだ構成どおりに「管理登録」できます。登録済みの構成は、PAKとUE4SSの`mods.txt`をまとめて有効化/無効化できます（Lua/ネイティブのファイルは移動・削除しません）。変化があれば「要再確認」として操作を止めます。
- **UE4SS mods.txtの読み込み順**: UE4SSはmods.txtの上から順に読み込みます（公式仕様）。選んだMODの順番だけを入れ替えられます（組み込みMOD・Keybindsは固定）。
- **専用サーバー（Windows）**: `PalServer.exe`のフォルダを選ぶと、Workshopパッケージ・サーバー対応（IsServer）・展開状態を確認し、`PalModSettings.ini`の`ActiveModList`で有効/無効を切り替えられます（再起動はご自身で）。
- **プロファイル**: 「どのPAKを有効/無効にしたいか」を保存し、現在の状態との差分・必要な操作・バックアップ対象をPreviewできます。
- **依存・競合・読み込み順の診断**: 前提MODの不足、競合候補、強い根拠のある順序制約を表示します（勝者は決めません）。
- **Steam Workshop**: パッケージ（Info.json）とインストール済みファイルの対応候補を表示し、各MODの公式ページを開けます。購読・購読解除はSteamの画面で行います（PalGuardは行いません）。
- **UE4SS / PalSchema の状態確認**: バージョン根拠、公式リリース、更新プランのPreview、中断した処理の復旧。
- **診断レポートの書き出し**（Markdown / JSON）。

## できないこと（未対応として表示されます）

- Lua スクリプト / ネイティブDLL ファイル自体のインストール・更新・削除（有効/無効はmods.txtのみ）
- `ActiveModList` やPAKの読み込み順の変更（公式に順序の意味が定義されていないため）、クライアント側`PalModSettings.ini`の編集（ゲーム内のMod管理で行うのが公式手順）
- Steam Workshop の購読・解除をPalGuardが直接行うこと、Workshopファイルの変更
- 専用サーバーの起動・停止・起動オプション変更、Workshopソースや展開済みファイルの削除
- PalGuard以外でインストールされたMODの削除・更新
- 未知のファイルの自動整理・削除
- Linux版専用サーバー、Steam以外の版、Windows以外のOS

詳しくは [サポート範囲](docs/PALGUARD_1_0_SUPPORT_MATRIX.md) を見てください。

## インストール

1. [Releases](https://github.com/NaN-De-NaN/PalGuard-Releases/releases) から `PalGuard_2.1.1_x64-setup.exe` をダウンロードします。
2. 実行してインストールします（管理者権限は不要です）。インストーラはコード署名されていないため、Windows SmartScreen の警告が出ます（「詳細情報」→「実行」）。
3. スタートメニューから PalGuard を起動します。

## 使い方

1. **パルワールドを終了**し、Steamがパルワールドを更新・インストール中でないことを確認します（画面のチェックボックスで確認します）。
2. 「Palworldフォルダーを選択」で、`...\steamapps\common\Palworld` を選びます。
3. 「スキャン」を押します。結果は「結果 → 意味 → 今すること」の順に表示されます。
4. MODを変更するときは、各操作の **Preview** を押し、対象・バックアップ対象・注意点を確認してから承認します。
5. 完了後はもう一度スキャンして状態を確認してください。

### MOD全体として管理したいとき

1. 「LogicMod PAK componentごとの操作」で、PalGuardでインストールしたPAKの「MOD全体の構成を確認」を押します。
2. 同じMODだと判断した候補にチェックを入れ、「登録内容をPreview」→「この構成で管理登録する」。
3. 「MOD全体の管理」で状態を確認し、「MOD全体を有効化/無効化 Preview」→「承認して実行する」で、PAKとmods.txtの対象行をまとめて切り替えられます。mods.txtが1つに確定できない場合（ControllingModsTxt、複数Modsフォルダ、enabled.txt など）は安全のため停止します。

### プロファイルを使うとき

1. 「現在の状態から新しいプロファイルを作る」で名前を付け、各PAKの望む状態を選んで保存します。
2. 「差分をPreview」で、必要な操作とバックアップ対象を確認します。
3. 「Manual PAK …件を有効化/無効化の選択に反映」を押すと、Manual PAK操作欄に選択が入ります。そこでPreview → 承認して実行します（反映しただけでは何も変わりません）。

## もし処理が中断したら

PalGuard は変更の前にバックアップを取り、処理を記録しています。PCの電源断などで中断した場合、次回起動時に **復旧** の案内が表示されます。
復旧が終わるまで、ほかの変更操作は安全のため止まります。バックアップと記録は自動で削除されません。

## 注意

- 利用は自己責任です。MODはゲームのクラッシュやセーブ破損の原因になることがあります。重要なセーブデータは自分でもバックアップしてください。
- 診断レポートにはPCのフォルダパスが含まれることがあります。共有する前に内容を確認してください。

## 開発者向け

- 開発起動: `npm ci` → `npm run dev`（Windowsでは `dev-tauri.bat`）
- テスト: `npm test` / `npm run test:rust` / `npm run typecheck`
- リリース手順: [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md)

## ライセンスと配布について

PalGuard は、公式の未改変バイナリを個人・組織で無料利用できるフリーウェアです。PalGuard 本体は現在オープンソースではありません。ソースコードを閲覧できても、複製・改変・公開・配布する権利は付与されません。PalGuard バイナリの再配布などは [LICENSE](LICENSE) に従ってください。公式の [ダウンロードページ](https://github.com/NaN-De-NaN/PalGuard-Releases/releases) のリンク共有はできます。第三者ソフトウェアには各ソフトウェアのライセンスが適用されます。詳しくは [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) をご覧ください。

## 作成者

ざんと（NaN-De-NaN）
