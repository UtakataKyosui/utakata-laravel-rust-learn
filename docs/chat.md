# Google ログイン付きチャット

ログインした全員が 1 つの部屋で会話するチャット。ログイン手段は Google のみ。

## 構成

| 役割 | 場所 |
| --- | --- |
| ログイン画面・ログアウト | `src/http/handlers/sessions.rs`, `resources/js/pages/auth/Login.tsx` |
| Google OAuth のリダイレクトとコールバック | `src/http/handlers/social.rs` |
| メッセージ一覧・投稿 | `src/http/handlers/messages.rs`, `resources/js/pages/chat/Index.tsx` |
| リアルタイム通知 | `MessageSent` イベント (`src/events/mod.rs`) を private チャンネル `chat` に配信 |
| チャンネル認可 | `src/routes/channels.rs`（ログイン済みユーザーのみ購読可） |

`messages` prop は Inertia の live prop になっている。`MessageSent` を受け取った他のタブは、メッセージ一覧を部分リロードで取り直す。配信ペイロードにはメッセージ ID しか載せない。本文と名前は、各タブが自分の権限で取り直す。

ユーザーは `provider` と `provider_id` で特定し、メールアドレスだけで照合しない。Google が確認済みとしたメールアドレスに限り、既存アカウントと紐付ける。

## ローカルでの起動

1. Google Cloud Console で「OAuth クライアント ID（ウェブアプリケーション）」を作成する。承認済みのリダイレクト URI に `http://localhost:8000/auth/google/callback` を登録する。
2. `.env` に次を設定する。

   ```ini
   GOOGLE_CLIENT_ID=...
   GOOGLE_CLIENT_SECRET=...

   BROADCAST_CONNECTION=reverb
   REVERB_APP_ID=local-app
   REVERB_APP_KEY=local-key
   REVERB_APP_SECRET=local-secret
   ```

3. `laravel migrate` を実行する。
4. 2 つのターミナルで `npm run dev`（アプリ・キューワーカー・Vite）と `laravel reverb:start` を起動する。

Google の認証情報が未設定だと、`/auth/google/redirect` は 404 を返す。`VITE_REVERB_APP_KEY` が空のときは、WebSocket の代わりに 3 秒ごとのポーリングでメッセージ一覧を更新する。

## 本番 (Render)

`render.yaml` のサービスは `deploy/render` ブランチからデプロイする。自動デプロイはオフなので、push 後にダッシュボードの Manual Deploy で反映する。

- `GOOGLE_CLIENT_ID` と `GOOGLE_CLIENT_SECRET` はダッシュボードで設定する（`sync: false`）。Google Cloud Console の OAuth クライアントには、承認済みのリダイレクト URI として `https://utakata-laravel-rust-learn-j5j7.onrender.com/auth/google/callback` を追加する。
- Reverb を置いていないので、配信は捨てられ、画面はポーリングで更新する。キューワーカーもないため、配信ジョブが `jobs` テーブルに溜まらないよう `BROADCAST_QUEUE_CONNECTION=sync` にしている。
- WebSocket でリアルタイム更新したくなったら、Reverb とキューワーカーを別サービスとして追加し、フロントのビルド時に `VITE_REVERB_*` を渡す。
