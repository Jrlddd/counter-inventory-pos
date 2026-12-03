import { readdir, readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline/promises';
import { stdin, stdout } from 'node:process';

async function main() {
    if (process.env.APP_ENV !== 'local' || process.env.MAIL_MAILER !== 'log') {
        throw new Error('This command requires local development with MAIL_MAILER=log.');
    }
    const term = createInterface({ input: stdin, output: stdout });
    let email;
    try {
        email = (process.argv[2] || (await term.question('Shop account email: '))).trim().toLowerCase();
    } finally {
        term.close();
    }
    if (!/^[^\s<>@]+@[^\s<>@]+$/.test(email)) throw new Error('Enter the email address you used to register.');
    const dir = new URL('../storage/logs/', import.meta.url);
    const logs = (await readdir(dir))
        .filter((name) => /^laravel\.\d{4}-\d{2}-\d{2}\.log$/.test(name))
        .sort()
        .reverse();
    for (const file of logs.slice(0, 2)) {
        const lines = (await readFile(new URL(file, dir), 'utf8')).split(/\r?\n/);
        for (const line of lines.reverse()) {
            if (!line.includes('Mail logged') || !line.includes(' text=')) continue;
            const to = line.match(/\bto="((?:\\.|[^"\\])*)" cc=/)?.[1];
            if (!to || (to.match(/<([^<>]+)>$/)?.[1] ?? to).toLowerCase() !== email) continue;
            const text = line.slice(line.indexOf(' text='));
            const link = text.match(
                /https?:\/\/(?:localhost|127\.0\.0\.1|\[::1\])(?::\d+)?\/verify-email\/\d+\/[a-f0-9]+\?[^\s\\"<>]+/i,
            )?.[0];
            if (!link) continue;
            const url = new URL(link.replaceAll('&amp;', '&'));
            if (!/^[a-f0-9]{64}$/i.test(url.searchParams.get('signature') ?? '')) continue;
            if (Number(url.searchParams.get('expires')) * 1000 <= Date.now()) continue;
            stdout.write('Open this link in the browser where you signed in:\n' + url.href + '\n');
            return;
        }
    }
    throw new Error(
        'No current verification link found. With npm run dev running, click Resend verification link, wait a moment, then run this command again.',
    );
}

main().catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
});
