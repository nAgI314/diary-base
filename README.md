# githubを使って日記を書く

GitHub上で日記を管理するためのシンプルなRust製CLIツール。
### 使い方
1. このリポジトリをクローン
    - `git clone https://github.com/nAgI314/diary-base.git`
2. クローンしたリポジトリを開く
    - `cd diary-base`
3. `cargo run` で今日の分のページを作成
4. 作られたページに日記を書く
5. 画像は作成されたディレクトリに配置
6. コミットしてプッシュ

### 用意するもの
- Rust（cargo が使える環境）
  -  https://www.rust-lang.org/ja/tools/install からインストール

### tips
コマンドライン引数に数字でn日前のページを作成できる
ex）`cargo run 3`で三日前の日記のページを作る
- その他
  - `cargo run y` 昨日
  - `cargo run index` index.jsonを更新 

### ブラウザから日記を簡単に振り返る
[こちらのリポジトリ](https://github.com/nAgI314/diary-beta-)のセットアップをすると、ここで書いた日記を、ブラウザからカレンダーのように確認することができる
これをする際は、リポジトリの名前をdiary-baseからdiaryにしておくとよい。
https://nagi314.github.io/diary-beta-/
![web_app](image.png)

## 追加機能開発
rootのsrcの中にコマンドに利用したコードが入っているため、追加機能を作る際はそちらに追記してください。