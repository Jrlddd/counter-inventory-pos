# Counter inventory and POS

Counter is a point of sale for small shops that sell by the piece and by weight. A coffee shop can ring up two drinks and 75 g of chicharon on the same receipt. Each verified owner has a separate catalog, stock balance, and sales history. Prices are in Philippine pesos.

## Try it online

[Deploy a free trial on Render](https://render.com/deploy?repo=https://github.com/Jrlddd/counter-inventory-pos)

1. Sign up for Resend with the email address you will use for your test shop. Create a [sending API key](https://resend.com/api-keys).
2. Open the deployment link above. Connect your GitHub account if prompted. Review the free web service and free PostgreSQL database. Enter the key in Render's private `RESEND_API_KEY` field, then deploy.
3. When Render marks the web service **Live**, open its HTTPS URL, choose **Create a shop**, and use your Resend account email. Open the verification message in the same browser where you registered. Your shop should open. To try the register, add a product priced at ₱120 per 100 g, receive stock, then ring up 75 g for ₱90.

The default sender, `onboarding@resend.dev`, delivers to your own Resend account email. To invite other testers, verify a domain you control and change `MAIL_FROM_ADDRESS` in the Blueprint to a sender on that domain before redeploying. [Resend testing rules](https://resend.com/docs/knowledge-base/403-error-resend-dev-domain)

Use sample shop data. Render's free PostgreSQL database expires after 30 days. The web service sleeps after 15 minutes of inactivity, so the first visit can take longer. The email worker runs alongside the web server while it is awake. [Render free-tier details](https://render.com/docs/free)

## Run locally

Install the Rust version specified in `Cargo.toml` or later, Node.js 24.11 or later in the 24.x series, and PostgreSQL. Copy `.env.example` to `.env`, create a local database, and set `DATABASE_URL` for it. From the project directory run:

```sh
npm ci
cargo run -- key:generate
cargo run -- migrate
npm run dev
```

Open [the local shop](http://localhost:8000). Vite serves the development frontend. Local verification messages go to the application log. Run `npm run mail:link` in a second terminal to retrieve your verification link.

See [Running Counter](SHOP.md) for the shop workflow, existing inventory, and production checks.
