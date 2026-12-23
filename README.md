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

サービスを実行するユーザーで、サービスの作業ディレクトリに移動して unit を出力します。
次は、この Cargo ワークスペースを作業ディレクトリにする例です。
`HOME` と、設定済みの `XDG_CONFIG_HOME`、`XDG_CACHE_HOME`、`XDG_DATA_HOME` が unit に入ります。

```sh
cargo run --release -- --print-systemd-unit > shanghai.service
```

管理者は unit を管理者専用の一時ディレクトリにコピーします。
コピーの全体を読み、`User=` と `Group=` が意図した一般ユーザーとグループを指し、
`ExecStart=` と `WorkingDirectory=` が想定どおりであることを確認します。

```sh
stage="$(sudo mktemp -d /etc/systemd/system/.shanghai.XXXXXXXX)" &&
  sudo install -o root -g root -m 0644 -T -- shanghai.service "$stage/shanghai.service" &&
  sudo cat -- "$stage/shanghai.service"
```

旧手順でシンボリックリンクを導入している場合は、配置前に自動起動の有効状態を
`systemctl is-enabled shanghai.service` で確認し、
`sudo systemctl disable --no-reload shanghai.service` で旧 unit へのリンクを解除します。

確認したコピーを `/etc/systemd/system/shanghai.service` に通常ファイルとして配置します。

```sh
sudo mv -fT -- "$stage/shanghai.service" /etc/systemd/system/shanghai.service &&
  sudo rmdir -- "$stage"
```

移行前に自動起動が有効だった場合は `sudo systemctl enable --no-reload shanghai.service` で
再設定します。その後、`sudo systemctl daemon-reload` で定義を読み込みます。
稼働中のサービスに新しい環境変数を反映するには、`sudo systemctl restart shanghai.service` を実行します。

```sh
# systemd 管理下のサービスとして起動と終了
systemctl start shanghai
systemctl status shanghai
systemctl stop shanghai
# ログ (stdout/stderr) の確認
journalctl -u shanghai
```

systemd サービスとして使用可能になったら、enable コマンドで自動起動を有効化できます。

```sh
systemctl enable shanghai
```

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
