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

Google の認証情報が未設定だと、`/auth/google/redirect` は 404 を返す。`VITE_REVERB_APP_KEY` が空のときはリアルタイム更新が無効になり、他の人の投稿はリロードしないと表示されない。

## 未対応: 本番 (Render) での有効化

`render.yaml` の現構成では次が足りていない。

- Reverb サーバーがない。`BROADCAST_CONNECTION` が未設定なので配信は捨てられ、他の人の投稿はリロードするまで表示されない。
- キューワーカーがない。ブロードキャストはキュー経由で送られる。Reverb を用意しても、ワーカーを置くか `MessageSent` を `immediately` にする必要がある。
- `GOOGLE_CLIENT_ID` と `GOOGLE_CLIENT_SECRET` が envVars にない。Google 側には本番のコールバック URL `https://<host>/auth/google/callback` も登録する。
- フロントのビルド時に `VITE_REVERB_*` が渡らないと、クライアントはリアルタイム更新を無効にする。

対応案は 2 つある。Reverb とワーカーを別サービスとして `render.yaml` に追加するか、本番だけ Inertia の `usePoll` によるポーリングにフォールバックする。
