# Running Counter

Each verified owner account has its own inventory, cash register, and sales history. This version supports one login per shop. Prices are in Philippine pesos, weighed products use whole grams, and daily sales use the Manila calendar day.

## Local development

Run `cargo run -- migrate`, then `npm run dev`. Open [the local shop](http://localhost:8000). The dev command starts the Rust server, queue worker, and Vite. Choose **Create a shop**, enter a shop name and email address, and open the verification link in the same browser. With the local log mailer, run `npm run mail:link` in a second project terminal, enter your shop email, and open the printed link in the browser where you signed in. This reads the mail written by the worker under `storage/logs`. For older local configurations, enable `LOG_CHANNEL=stderr,daily` and `LOG_DAILY_LEVEL=warn,laravel::mail=debug`, then click **Resend verification link**. Keep that output private because it can contain working verification and password reset links.

In **Products & stock**, add a product, then choose **Adjust stock** to enter its opening balance. A price of ₱120 per 100 g makes a 75 g sale ₱90. The POS deducts stock on successful checkout and keeps a receipt with the price at the time of sale.

## Existing shop data

The ownership migration preserves all pre-account products, stock movements, and receipts. Only an operator with command-line access can assign unowned data. Verify the intended owner's email, then preview the affected counts:

```sh
cargo run -- shop:assign-legacy owner@example.com
```

After confirming that **all** pre-account records belong to that shop, run the command with `--apply`. It assigns only unowned products and receipts in one transaction. Stock movements stay linked to their original products.

## Before accepting hosted shops

1. Provision a private PostgreSQL database with a dedicated application role. Configure automated backups and restore one into staging. Keep the local development database separate.
2. Use a dedicated production `APP_KEY`, `APP_ENV=production`, `APP_DEBUG=false`, and an HTTPS `APP_URL`. Configure the TLS proxy and trust only its addresses. Use secure, HTTP-only session cookies and the default Lax same-site setting. Protect the key and database credentials in the host's secret store.
3. Use database or Redis sessions and cache, and a persistent queue. Configure a real mail transport and verified sender. For example, the installed framework supports `MAIL_MAILER=resend`, `RESEND_API_KEY`, and `MAIL_FROM_ADDRESS`. Supervise the queue worker and alert on failed jobs.
4. Build with `npm ci`, `npm run build`, and `cargo build --release --locked`. Deploy the binary with `public/build`, `resources/views`, and writable storage. Exclude `public/hot`, local logs, and the development `.env`.
5. From the release directory, run `my-rust-app shop:check-launch`. It reports configuration problems without printing secret values. Back up the database, stop older application versions, and run `my-rust-app migrate --force` before serving traffic. Supervise `my-rust-app` and `my-rust-app queue:work`, and monitor `/up`, server errors, and database capacity.
6. Verify a new account and reset its password through a real inbox in staging. Complete a test sale and confirm its receipt and stock deduction. A settings check cannot verify mail delivery, TLS termination, or a backup restore.

The launch command assumes the standard cache, session, and queue connection names listed above. Billing and additional staff logins are outside this version.
