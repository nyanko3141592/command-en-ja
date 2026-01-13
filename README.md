# CommandEnJa

左右のCommandキー単体押しで英数/かなを切り替える軽量macOSアプリ。

[⌘英かな](https://ei-kana.appspot.com/) のRust製クローン。

## 機能

- **左Command** 単体押し → 英数（ABC）に切り替え
- **右Command** 単体押し → かなに切り替え
- Command+C などの組み合わせでは入力ソースは変わらない

## 特徴

- **超軽量**: バイナリサイズ約350KB
- **低メモリ**: Rust製でメモリ使用量最小
- **シンプル**: 設定不要、インストールして即使える

## 動作環境

- macOS 12.0+ (Monterey以降)
- アクセシビリティ権限が必要

## インストール

### 1. ビルド

```bash
git clone <repository>
cd command-en-ja
cargo build --release
strip target/release/command-en-ja
```

### 2. バイナリを配置

```bash
mkdir -p ~/bin
cp target/release/command-en-ja ~/bin/
```

### 3. アクセシビリティ権限を設定

**重要: この設定をしないと動作しません**

1. **システム設定** を開く
2. **プライバシーとセキュリティ** → **アクセシビリティ** を選択
3. 左下の **「+」ボタン** をクリック
4. `Cmd+Shift+G` を押して以下を入力:
   ```
   ~/bin/command-en-ja
   ```
5. **開く** をクリック
6. `command-en-ja` にチェックが入っていることを確認

または、Finderで `~/bin` を開いて `command-en-ja` をアクセシビリティ画面に**ドラッグ&ドロップ**でも可。

### 4. 自動起動を設定 (オプション)

Mac起動時に自動で実行するには、LaunchAgentを設定します。

```bash
cat > ~/Library/LaunchAgents/com.commandenja.plist << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.commandenja</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/YOUR_USERNAME/bin/command-en-ja</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/command-en-ja.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/command-en-ja.err</string>
</dict>
</plist>
EOF
```

**注意**: `YOUR_USERNAME` を自分のユーザー名に置き換えてください。

LaunchAgentを有効化:

```bash
launchctl load ~/Library/LaunchAgents/com.commandenja.plist
```

## 使い方

### 手動で実行

```bash
~/bin/command-en-ja
```

### サービスの管理

```bash
# 停止
launchctl stop com.commandenja

# 開始
launchctl start com.commandenja

# 無効化（自動起動を止める）
launchctl unload ~/Library/LaunchAgents/com.commandenja.plist

# 有効化
launchctl load ~/Library/LaunchAgents/com.commandenja.plist
```

### ログの確認

```bash
cat /tmp/command-en-ja.log
cat /tmp/command-en-ja.err
```

## アンインストール

### 1. サービスを停止・削除

```bash
launchctl unload ~/Library/LaunchAgents/com.commandenja.plist
rm ~/Library/LaunchAgents/com.commandenja.plist
```

### 2. バイナリを削除

```bash
rm ~/bin/command-en-ja
```

### 3. アクセシビリティ権限から削除

1. **システム設定** を開く
2. **プライバシーとセキュリティ** → **アクセシビリティ** を選択
3. `command-en-ja` を選択
4. **「-」ボタン** をクリックして削除

## トラブルシューティング

### 入力ソースが切り替わらない

1. アクセシビリティ権限が許可されているか確認
2. サービスが動いているか確認: `launchctl list | grep commandenja`
3. ログを確認: `cat /tmp/command-en-ja.err`

### 権限ダイアログが表示されない

手動でアクセシビリティに追加してください（上記「アクセシビリティ権限を設定」参照）

## ライセンス

MIT
