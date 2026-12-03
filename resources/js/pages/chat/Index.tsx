import { Form, Link, usePage, usePoll } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import type { SharedProps } from '../../types';

interface Message {
    id: number;
    body: string;
    created_at: string;
    user: {
        id: number;
        name: string;
        avatar: string | null;
    };
}

interface Props {
    messages: Message[];
}

export default function Index({ messages }: Props) {
    const { name, auth } = usePage<SharedProps>().props;
    const bottom = useRef<HTMLDivElement>(null);

    usePoll(3000, { only: ['messages'] }, { autoStart: !import.meta.env.VITE_REVERB_APP_KEY });

    useEffect(() => {
        bottom.current?.scrollIntoView({ block: 'end' });
    }, [messages.length]);

    return (
        <div className="flex h-screen flex-col bg-zinc-50 text-zinc-900">
            <header className="flex items-center justify-between border-b border-zinc-200 bg-white px-6 py-3">
                <h1 className="font-semibold">{name} Chat</h1>
                <div className="flex items-center gap-3 text-sm">
                    <span className="text-zinc-500">{auth.user?.name}</span>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        className="rounded-md border border-zinc-300 px-3 py-1 transition hover:bg-zinc-100"
                    >
                        ログアウト
                    </Link>
                </div>
            </header>

            <main className="flex-1 overflow-y-auto px-6 py-4">
                <ul className="mx-auto flex max-w-2xl flex-col gap-3">
                    {messages.length === 0 && (
                        <li className="py-12 text-center text-sm text-zinc-400">
                            まだメッセージはありません。最初の一言をどうぞ。
                        </li>
                    )}
                    {messages.map((message) => (
                        <ChatMessage key={message.id} message={message} mine={message.user.id === auth.user?.id} />
                    ))}
                </ul>
                <div ref={bottom} />
            </main>

            <footer className="border-t border-zinc-200 bg-white px-6 py-3">
                <Form
                    action="/messages"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="mx-auto flex max-w-2xl flex-col gap-1"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-2">
                                <input
                                    name="body"
                                    autoComplete="off"
                                    autoFocus
                                    placeholder="メッセージを入力"
                                    className="flex-1 rounded-lg border border-zinc-300 px-3 py-2 text-sm outline-none focus:border-zinc-500"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
                                >
                                    送信
                                </button>
                            </div>
                            {errors.body && <p className="text-xs text-red-600">{errors.body}</p>}
                        </>
                    )}
                </Form>
            </footer>
        </div>
    );
}

function ChatMessage({ message, mine }: { message: Message; mine: boolean }) {
    const time = new Date(message.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });

    return (
        <li className={`flex items-end gap-2 ${mine ? 'flex-row-reverse' : ''}`}>
            {message.user.avatar ? (
                <img src={message.user.avatar} alt="" referrerPolicy="no-referrer" className="size-8 rounded-full" />
            ) : (
                <span className="flex size-8 items-center justify-center rounded-full bg-zinc-300 text-xs font-medium">
                    {message.user.name.slice(0, 1)}
                </span>
            )}
            <div className={`flex max-w-[75%] flex-col gap-0.5 ${mine ? 'items-end' : 'items-start'}`}>
                <span className="text-xs text-zinc-500">
                    {message.user.name} · {time}
                </span>
                <p
                    className={`rounded-2xl px-3 py-2 text-sm break-words whitespace-pre-wrap ${
                        mine ? 'bg-zinc-900 text-white' : 'bg-white text-zinc-900 ring-1 ring-zinc-200'
                    }`}
                >
                    {message.body}
                </p>
            </div>
        </li>
    );
}
