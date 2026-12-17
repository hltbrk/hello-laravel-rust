import { useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';

type Lang = 'tr' | 'en';

// Mirrors `WallCard` in src/http/handlers/wall_messages.rs (WallMessage fields flattened + greeting).
type WallCard = {
    id: number;
    name: string;
    lang: Lang;
    message: string;
    created_at: string;
    updated_at: string;
    greeting: string;
};

interface Props {
    messages: WallCard[];
    messageCount: number;
}

const badgeStyles: Record<Lang, string> = {
    tr: 'bg-red-100 text-red-700 dark:bg-red-950 dark:text-red-300',
    en: 'bg-blue-100 text-blue-700 dark:bg-blue-950 dark:text-blue-300',
};

export default function Index({ messages, messageCount }: Props) {
    const { toast } = usePage().flash;

    return (
        <AppLayout>
            <div className="px-6 py-12">
                <main className="mx-auto flex max-w-2xl flex-col gap-6">
                    <header className="flex flex-col gap-1">
                        <h1 className="text-2xl font-semibold">Selam Duvarı</h1>
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Toplam {messageCount} selamdan en yeni {messages.length} tanesi, en yenisi en üstte.
                        </p>
                    </header>

                    {typeof toast === 'string' && (
                        <div
                            role="status"
                            className="rounded-lg bg-green-100 px-4 py-3 text-sm font-medium text-green-800 dark:bg-green-950 dark:text-green-300"
                        >
                            {toast}
                        </div>
                    )}

                    <WallForm />

                    {messages.length === 0 ? (
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">Duvar henüz boş.</p>
                    ) : (
                        <ul className="flex flex-col gap-4">
                            {messages.map((card) => (
                                <li
                                    key={card.id}
                                    className="flex flex-col gap-2 rounded-lg bg-white p-5 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]"
                                >
                                    <div className="flex items-center gap-3">
                                        <span className="font-medium">{card.name}</span>
                                        <span
                                            className={`rounded px-2 py-0.5 text-xs font-semibold uppercase ${badgeStyles[card.lang]}`}
                                        >
                                            {card.lang}
                                        </span>
                                        <time
                                            dateTime={card.created_at}
                                            className="ml-auto text-xs text-[#706f6c] dark:text-[#A1A09A]"
                                        >
                                            {formatUtc(card.created_at)}
                                        </time>
                                    </div>
                                    <p className="text-lg font-semibold">{card.greeting}</p>
                                    <p className="text-[#706f6c] dark:text-[#A1A09A]">{card.message}</p>
                                </li>
                            ))}
                        </ul>
                    )}
                </main>
            </div>
        </AppLayout>
    );
}

// Field names match `NewWallMessage` in src/http/handlers/wall_messages.rs.
function WallForm() {
    const { data, setData, post, processing, errors, reset } = useForm({
        name: '',
        lang: 'tr' as Lang,
        message: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/wall', {
            preserveScroll: true,
            onSuccess: () => reset('message'),
        });
    }

    const inputClass =
        'rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]';

    return (
        <form
            onSubmit={submit}
            className="flex flex-col gap-3 rounded-lg bg-white p-5 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]"
        >
            <div className="flex gap-3">
                <label className="flex grow flex-col gap-1 text-sm">
                    İsim
                    <input
                        type="text"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        className={inputClass}
                    />
                    {errors.name && <span className="text-xs text-red-600">{errors.name}</span>}
                </label>

                <label className="flex flex-col gap-1 text-sm">
                    Dil
                    <select
                        value={data.lang}
                        onChange={(event) => setData('lang', event.target.value as Lang)}
                        className={inputClass}
                    >
                        <option value="tr">Türkçe</option>
                        <option value="en">English</option>
                    </select>
                    {errors.lang && <span className="text-xs text-red-600">{errors.lang}</span>}
                </label>
            </div>

            <label className="flex flex-col gap-1 text-sm">
                Mesaj
                <textarea
                    value={data.message}
                    onChange={(event) => setData('message', event.target.value)}
                    rows={3}
                    className={inputClass}
                />
                {errors.message && <span className="text-xs text-red-600">{errors.message}</span>}
            </label>

            <button
                type="submit"
                disabled={processing}
                className="self-end rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
            >
                {processing ? 'Gönderiliyor…' : 'Selam bırak'}
            </button>
        </form>
    );
}

// Formats on the string itself so server (SSR) and browser render the same text.
function formatUtc(timestamp: string): string {
    return `${timestamp.slice(0, 16).replace('T', ' ')} UTC`;
}
