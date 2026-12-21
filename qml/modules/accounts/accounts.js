.pragma library

// The accounts kit's words and helpers: what every
// app's accounts module shares. Pure functions; an app's module passes its
// own words where they differ.

// How long ago, in words ("3 min ago", "2 h ago", "yesterday").
function ago(now, ms) {
    if (!ms)
        return "never";
    const m = Math.max(0, Math.round((now - ms) / 60000));
    if (m < 1)
        return "just now";
    if (m < 60)
        return m + " min ago";
    const h = Math.round(m / 60);
    if (h < 24)
        return h + " h ago";
    const d = Math.round(h / 24);
    return d === 1 ? "yesterday" : d + " days ago";
}

// A duration ("41 s", "2 min"); "" for none.
function took(ms) {
    if (!ms)
        return "";
    const s = Math.round(ms / 1000);
    return s < 60 ? s + " s" : Math.round(s / 60) + " min";
}

// The shared connection-test problems (the Rust kit's check::Problem):
// [words, hint]. An app passes its own over these (`own`).
const problems = {
    tls: ["The certificate was not accepted (TLS)", "Self-signed or expired? It is checked as a browser would."],
    dns: ["That name was not found", "Check the address."],
    connection: ["Nothing answered at that address", "The server is down, the port is wrong, or it is not reachable from here."],
    timeout: ["The server did not answer in time", "Slow or blocked: try again, or check the address."],
    network: ["The server could not be reached", ""],
    not_found: ["Nothing there (404)", "Use the address the web UI has."],
    login_page: ["A login page answered instead", "Turn on \"A login page in front\" and give its user and password."],
    proxy_auth: ["The login page in front refused the user or password", "Check the proxy user and password."],
    auth: ["Wrong user or password", "The server answered, but did not take them."],
    wrong_kind: ["That is not the right kind of server", "Check the address."],
    server: ["The server answered with an error", ""],
    bad_url: ["The address must start with https://", "http:// only to localhost, a private address or .local."]
};

// A test's line and hint: {tone: "ok"|"warn"|"error"|"busy", text, hint}.
//   c:     state.<app>.check (null: nothing)
//   opts:  {server: the fallback name ("Subsonic"), bits: extra words after
//          the server ("OpenSubsonic"), warns: {warn: hint}, problems: {kind:
//          [words, hint]} over the shared ones}
function checkLine(c, opts) {
    if (!c)
        return null;
    const o = opts ?? {};
    if (c.step !== "done")
        return {
            tone: "busy",
            text: "Testing the connection…",
            hint: ""
        };
    if (c.ok) {
        const bits = [c.server ?? o.server ?? ""].concat(o.bits ?? []);
        if (c.latency_ms !== null && c.latency_ms !== undefined)
            bits.push(c.latency_ms + " ms");
        return {
            tone: c.warn ? "warn" : "ok",
            text: bits.join(" · "),
            hint: Object.assign({
                unchecked: "The server answers; user and password were not checked (none given)."
            }, o.warns ?? {})[c.warn ?? ""] ?? ""
        };
    }
    const p = Object.assign({}, problems, o.problems ?? {})[c.problem ?? ""] ?? [c.problem ?? "Error", ""];
    return {
        tone: "error",
        text: p[0],
        hint: p[1]
    };
}

// The shared sign-in errors, in words; an app passes its own over these.
const errors = {
    auth: "Wrong user or password",
    proxy_auth: "The proxy in front refused the password",
    no_password: "Sign in needed",
    needed: "Sign in needed",
    keyring: "The keyring could not be read",
    keyring_locked: "The keyring is locked",
    password_file: "The password file could not be read",
    password_command: "The password command failed",
    not_found: "No server at that address",
    bad_reply: "The server's answer was not understood",
    server: "The server answered with an error",
    timeout: "The server did not answer",
    network: "The server could not be reached",
    tls: "The certificate was not accepted",
    store: "The accounts file could not be written",
    bad_url: "The address must start with https:// (http only to localhost)",
    bad_name: "Use only letters, digits, '.', '_' or '-' in the name (1-64)",
    taken: "That name is taken: pick another",
    in_config: "Managed by the config: remove it there",
    empty: "Something is missing",
    denied: "The sign-in was refused",
    timed_out: "Nothing came back in time",
    cancelled: "Cancelled",
    code: "That code was not accepted",
    no_shared: "That shared account is gone: sign in again",
    no_user: "The server did not say who signed in"
};

function errorText(kind, own) {
    return Object.assign({}, errors, own ?? {})[kind] ?? (kind !== "" ? kind : "Error");
}

// --- Checks per field (the add forms) ---------------------------------------

// What is wrong with an account name, in words for under its field ("" :
// fine). The Rust kit's rule: 1-64 letters, digits, '.', '_' or '-'.
//   taken: the names the app has already
function nameProblem(name, taken) {
    const n = (name ?? "").trim();
    if (n === "")
        return "Give the account a name";
    if (!/^[A-Za-z0-9._-]+$/.test(n))
        return "Use only letters, digits, '.', '_' or '-' (no spaces)";
    if (n.length > 64)
        return "Keep the name to 64 characters";
    if ((taken ?? []).includes(n))
        return "That name is taken: pick another";
    return "";
}

// What is wrong with a server address ("" : fine); the service checks the
// rest (https, or http only to this machine).
function urlProblem(url) {
    const u = (url ?? "").trim();
    if (u === "")
        return "Give the server's address";
    if (!/^https?:\/\/[^\s/]+/.test(u))
        return "Start the address with https://";
    return "";
}

// The field a service's error kind belongs to ("" : the whole form).
const errorFields = {
    bad_name: "name",
    taken: "name",
    bad_url: "url"
};

function errorField(kind) {
    return errorFields[kind ?? ""] ?? "";
}

// Whether the account's fix is a sign-in: "Sign in needed" (a config
// account on a fresh install), or a refused one; not for a password file
// or command (the app can't sign those in).
function needsSignIn(a) {
    if (!a || a.enabled === false || a.auth === "file")
        return false;
    return a.login === "needed" || a.login === "expired" || (a.status === "error" && ["auth", "no_password", "proxy_auth"].includes(a.error ?? ""));
}

// A one-time code typed in full (an authenticator's or an emailed six
// digits; spaces ignored): the code step sends it without Enter.
function fullCode(text) {
    return /^\d{6}$/.test((text ?? "").replace(/\s/g, ""));
}

// The facts' "From" line: where the account comes from.
function fromText(a, appWord) {
    if (a?.source === "app")
        return "Added in the " + (appWord ?? "app");
    return "Managed by " + (a?.managed_by || "the config") + " (read-only here: change it there)";
}

// --- Shared accounts (<state>/spectra/accounts.json) ---------------------

// The row's or facts' words for an account that uses a shared one
// ("your Nextcloud account"); "" for one with its own login.
function sharedNote(a, serviceName) {
    return a?.shared ? "your " + (serviceName ?? "shared") + " account" : "";
}

// Who a shared account is, in a line ("alice on cloud.example.org").
function sharedWho(s) {
    if (!s)
        return "";
    const host = (s.url ?? "").replace(/^[a-z]+:\/\//, "").replace(/[/?#].*$/, "");
    return (s.display_name || s.user || "") + (host ? " on " + host : "");
}

// --- Fill from the vault (173 VS1) -----------------------------------------

// The vault socket's client name the forms say hello as.
const vaultClient = "fill";

// The one message a sign-in form sends the vault: which window to fill
// (its class), the server, and the app's name for the sheet (optional), so
// the vault's own sheet opens pre-searched and types user, Tab, password
// into the focused field. It must come from the window's own qs process
// (the vault checks the sender against the focused window). Never a secret
// back over the socket (VA1): only `done` or `failed` with `op`
// "fill_request", once the whole fill ended.
function fillRequest(cls, url, app) {
    const m = {
        type: "fill_request",
        class: cls,
        url: url
    };
    if (app)
        m.app = app;
    return m;
}

// The address a sign-in form is for (`fill_page`): the vault's autofill
// takes it as the page of this process's window (only an app of `[fill]
// request_classes`; dropped with the connection; "" clears it).
function fillPage(url) {
    return {
        type: "fill_page",
        url: url ?? ""
    };
}

// The words for a failed fill ("" : show nothing, e.g. cancelled).
function fillError(error) {
    const e = error ?? "";
    if (e === "" || e === "cancelled")
        return "";
    if (e.startsWith("busy"))
        return "The vault is busy with another fill";
    if (e.startsWith("fill requests are off"))
        return "Filling from the vault is turned off in its config";
    if (e.startsWith("no server address"))
        return "Type the server's address first";
    return "The vault could not fill this: " + e;
}
