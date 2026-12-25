# DollsKit

Github Actions:
[![Rust](https://github.com/yappy/DollsKit/actions/workflows/rust.yml/badge.svg)](https://github.com/yappy/DollsKit/actions/workflows/rust.yml)
[![Rust](https://github.com/yappy/DollsKit/actions/workflows/doc.yml/badge.svg)](https://github.com/yappy/DollsKit/actions/workflows/doc.yml)

yappy家の管理プログラム

## ドキュメント

GitHub Pages: <https://yappy.github.io/DollsKit/>

ドキュメントのソースは `docs/` 以下: [docs/index.md](./docs/index.md)

## ソースの入手

```sh
git clone <this_repository>
```

## ビルド

環境の整った人形、または PC の中で

```sh
cd shanghai
cargo build --release
# or
cargo b -r

# 以下は debug build となる
cargo build
```

Stable 版の Rust 環境があればビルドできるはず。

### リンクの高速化

[rust_tools.md](./docs/note/rust/tools.md) を参照。

## 管理プログラムの実行開始

### ディレクトリ

`$HOME` 相対で以下のディレクトリが使われます。
XDG 仕様に従い、`$XDG_*` 環境変数が存在すればそちらが優先して使われます。

* 設定ファイル
  * `$XDG_CONFIG_HOME` > `$HOME/.config`
* ログファイル
  * `$XDG_CACHE_HOME` > `$HOME/.cache`

### 仮実行

```sh
cargo run --release
# or
cargo r -r
```

### 設定

起動には設定ファイルが必要です。
初回起動時は設定ファイルが存在しないためエラーになりますが、
デフォルト設定ファイルが生成されるのでそれをコピーして作成してください。
ほぼすべての機能はデフォルトでは無効になっています。
存在しないキーはデフォルトファイルの内容が使われます。

```sh
cd ~/.config/shanghai
cp config_default.toml config.toml
```

### 本実行

```sh
cargo run --release
# or
cargo r -r

# コンソールへの出力を詳しくする
cargo run --release -- -v
```

### シグナル

* SIGINT
* SIGTERM
  * プログラムを終了します。
* SIGHUP
  * (プロセスを終了せずに) 再起動します。設定やリソースファイルのリロードに使えます。
* SIGUSR1
  * ログをフラッシュします。
    ディスク (SD Card) の寿命対策のため、これを行わないと最新のログがファイルに
    反映されません。

## システム起動時に自動起動

ユーザーサービスとして登録します。サービスを実行するユーザーで Cargo ワークスペースに移動し、
unit をそのユーザーの systemd 設定ディレクトリへ出力します。`HOME` と設定済みの
`XDG_CONFIG_HOME`、`XDG_CACHE_HOME`、`XDG_DATA_HOME` が unit に入ります。

```sh
unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
mkdir -p "$unit_dir"
cargo run --release -- --print-systemd-unit > "$unit_dir/shanghai.service"
```

`XDG_CONFIG_HOME` を独自設定している場合は、systemd のユーザーマネージャーも同じ設定を使うように
してください。標準設定では unit の配置先は `~/.config/systemd/user/` です。

この unit は、配置したユーザーの権限で実行されます。SSH ログイン前の起動を有効にするため、
linger を一度設定します。以下の `sudo` コマンドはユーザーの unit ファイルには書き込みません。

```sh
sudo loginctl enable-linger "$USER"
loginctl show-user "$USER" -p Linger
```

```sh
systemctl --user daemon-reload
systemctl --user enable --now shanghai.service
```

起動・停止・状態確認とログの確認は、サービスを実行するユーザーで行います。

```sh
systemctl --user status shanghai.service
systemctl --user restart shanghai.service
systemctl --user stop shanghai.service
journalctl --user -u shanghai.service
```

unit や環境変数を変更した場合は、unit を再出力してから `daemon-reload` と `restart` を実行します。

## 設定ファイル (config.toml) のヘルプ

ドキュメントの sys::config::Config にあります。

<https://yappy.github.io/DollsKit/doc/sys/config/struct.Config.html>

## テストのビルドと実行

```sh
cargo test
```

## ドキュメントのビルド

```sh
cargo doc --no-deps --document-private-items
```

## CI

GitHub Actions で自動ビルドを行っています。
`.github/workflows/` 以下を参照。

### 自動ビルド

push および pull request 時に debug/release ビルドおよびテストを行います。

### ドキュメントの自動更新

`doc` ブランチの `docs/` ディレクトリが GitHub Pages で公開されています。
`main` ブランチに変更が push されると自動で `doc` ブランチを更新します。

1. `doc` ブランチをチェックアウト
1. `doc` ブランチに `main` ブランチをマージ
1. `cargo doc` で Rust ドキュメントを自動生成
1. `docs/` 以下を更新して commit
1. push

## AI 開発

Codex のインストール方法: [codex.md](./docs/note/aidev/codex.md)

Beads によるイシュートラッキングを導入しています。
AI 向け指示ファイルは `bd` コマンドの存在を仮定しています。

インストール方法は [beads.md](./docs/note/aidev/beads.md) を参照。

`git clone` 後に一度だけ、`bd dolt bootstrap` を実行してください。
以降は `bd dolt pull` で更新可能です。
変更をアップロードするには `bd dolt push`。
