# 翔鶴

天城（amagi）の機能を Rust に移す独立プロジェクトです。現在はゲーム通信の送信フレームのみ実装しています。

## 実行時の構成

完成時は単一の Rust サーバープロセスでゲートウェイ、ゲームセッション、SDK／管理 API を動かします。待受ポートや内部モジュールは分けられます。PostgreSQL は既存の外部データベースとし、サーバープロセスから接続します。APK、データ生成、ADB、テストは開発時にだけ使用します。

## 移行と検証の順序

1. Go 版と通信フレーム・Protobuf のバイト列を比較します。不正入力の拒否など、意図的に変える挙動はテストに明記します。
2. データベースを使い捨ての PostgreSQL で立ち上げ、初期化、既存スキーマとの互換性、更新とロールバックを検証します。
3. 一つのプロセスで全待受を開始・停止できる状態にしてから、ログインとゲーム機能を順に移し、Go 版との比較を追加します。
4. Docker で再現できない起動・接続の問題は、必要になった時点で対象端末とクライアントの版を固定して確認します。

## APK 調査を減らす

- [AzurLaneLuaScripts](https://github.com/AzurLaneTools/AzurLaneLuaScripts) の JP データは、コミットと JP の版を記録して挙動の調査に使います。
- [amagi-data](https://github.com/Fokiiiiiii/amagi-data/tree/main/.github/workflows) はマスターデータの供給元です。データの版と生成元を確認し、通信仕様やセーブ互換性の根拠とは区別します。
- APK は上の資料で解決しない点に絞り、まずファイル一覧・マニフェスト・版を確認します。実機が必要な仮説は操作と観測結果を記録します。
- [rust-anything](https://docs.rs/rust-anything/latest/rust_anything/) は Go 版との比較に使えるか Docker 内で評価する候補です。翔鶴の実行時依存には含めていません。

## Docker でテスト

リポジトリのルートで PowerShell から実行します。

```powershell
docker run --rm --network none --cap-drop ALL --security-opt no-new-privileges --mount "type=bind,source=$($PWD.Path),target=/src,readonly" -w /src -e CARGO_TARGET_DIR=/tmp/target rust@sha256:ade39a710ef85f3506cffcfec3e8a24ba090badef1dff2fb798f71d878833fea cargo test --offline --locked
```

## 最初の照合結果

天城の `debug` コミット `648bcfccd85255b1a056b805a92de0459fb23e4c` の送信フレーム実装を、別の Docker コンテナで動かして基準にしました。空のペイロード、2 バイトのペイロード、最大長 65,530 バイトで、Go 版と同じ長さとヘッダーを確認しています。65,531 バイトでは Go 版の長さ欄が 0 に戻りますが、翔鶴はフレームを生成せず拒否します。

## 機能を追加するときの境界

| 責務 | 受け持つ処理 |
| --- | --- |
| 通信形式 | フレームと Protobuf の変換。ソケットや DB は持たない。 |
| 接続・起動 | 待受、タイムアウト、セッションの寿命、全体の停止。ゲームのルールは知らない。 |
| ゲーム機能 | 入力の検証、ルール、状態更新と応答。機能ごとにまとめる。 |
| データ | PostgreSQL の問い合わせとトランザクション、版付きのマスターデータ。 |

新しい機能は、対応するパケットとテストを決め、ゲーム側で既存のデータ操作を組み合わせます。共有処理は複数の機能で同じ規則を使う段階で切り出します。ゲームの規則と通信・DB の入出力は別々にテストします。
