/**
 * GOGquest ($GOG) — Waitlist Handler
 * Embed: <script src="waitlist.js"></script>
 *
 * SETUP:
 *  1. Ganti SUPABASE_URL dan SUPABASE_ANON_KEY di bawah
 *  2. Tambahkan HTML form dengan id="gog-waitlist-form"
 *  3. Input fields: name="wallet", name="x_handle", name="email"
 *  4. Tambahkan <div id="gog-waitlist-msg"></div> untuk feedback
 */

const SUPABASE_URL  = 'https://nltmbfdxzljysxdtiowp.supabase.co';
const SUPABASE_KEY  = 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6Im5sdG1iZmR4emxqeXN4ZHRpb3dwIiwicm9sZSI6ImFub24iLCJpYXQiOjE3Nzc0NDE5ODIsImV4cCI6MjA5MzAxNzk4Mn0.6g4p-Y-I58UmW1feu4-8jzTf6xSatm5t3ZtBn7jfcP8';
const TABLE         = 'waitlist';

// ── Validation helpers ──────────────────────────────────────────────────────

function isValidSolanaWallet(addr) {
  return /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(addr.trim());
}

function isValidEmail(email) {
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim());
}

function normalizeXHandle(handle) {
  return handle.replace(/^@/, '').trim().toLowerCase();
}

// ── Supabase fetch wrapper ──────────────────────────────────────────────────

async function supabaseInsert(data) {
  const res = await fetch(`${SUPABASE_URL}/rest/v1/${TABLE}`, {
    method:  'POST',
    headers: {
      'Content-Type':  'application/json',
      'apikey':         SUPABASE_KEY,
      'Authorization': `Bearer ${SUPABASE_KEY}`,
      'Prefer':        'return=minimal',
    },
    body: JSON.stringify(data),
  });
  return res;
}

async function supabaseCount() {
  const res = await fetch(`${SUPABASE_URL}/rest/v1/rpc/get_waitlist_count`, {
    method:  'POST',
    headers: {
      'Content-Type':  'application/json',
      'apikey':         SUPABASE_KEY,
      'Authorization': `Bearer ${SUPABASE_KEY}`,
    },
    body: '{}',
  });
  if (!res.ok) return null;
  return await res.json();
}

// ── UI helpers ──────────────────────────────────────────────────────────────

function showMsg(el, type, text) {
  // type: 'success' | 'error' | 'loading'
  el.className = `gog-msg gog-msg--${type}`;
  el.textContent = text;
  el.style.display = 'block';
}

function setButtonLoading(btn, loading) {
  btn.disabled = loading;
  btn.dataset.original = btn.dataset.original || btn.textContent;
  btn.textContent = loading ? 'Sending...' : btn.dataset.original;
}

// ── Main form handler ───────────────────────────────────────────────────────

async function handleWaitlistSubmit(e) {
  e.preventDefault();

  const form   = e.target;
  const msgEl  = document.getElementById('gog-waitlist-msg');
  const btn    = form.querySelector('button[type="submit"]');

  const wallet  = (form.wallet?.value   || '').trim();
  const xRaw    = (form.x_handle?.value || '').trim();
  const email   = (form.email?.value    || '').trim();

  // ── Client-side validation ──
  if (!wallet) {
    showMsg(msgEl, 'error', 'Wallet address is required.');
    return;
  }
  if (!isValidSolanaWallet(wallet)) {
    showMsg(msgEl, 'error', 'Invalid Solana wallet address.');
    return;
  }
  if (email && !isValidEmail(email)) {
    showMsg(msgEl, 'error', 'Invalid email address.');
    return;
  }

  const payload = {
    wallet_address: wallet,
    x_handle:       xRaw ? normalizeXHandle(xRaw) : null,
    email:          email || null,
  };

  setButtonLoading(btn, true);
  showMsg(msgEl, 'loading', 'Registering hunter...');

  try {
    const res = await supabaseInsert(payload);

    if (res.status === 201) {
      // Success
      showMsg(msgEl, 'success', '✓ Corvus has marked you. Welcome to the hunt.');
      form.reset();

      // Refresh live counter if element exists
      refreshCounter();

    } else if (res.status === 409) {
      showMsg(msgEl, 'error', 'This wallet, email, or X handle is already registered.');
    } else {
      const body = await res.text();
      console.error('Supabase error:', res.status, body);
      showMsg(msgEl, 'error', 'Something went wrong. Try again.');
    }

  } catch (err) {
    console.error('Network error:', err);
    showMsg(msgEl, 'error', 'Network error. Check your connection.');
  } finally {
    setButtonLoading(btn, false);
  }
}

// ── Live counter ────────────────────────────────────────────────────────────

async function refreshCounter() {
  const counterEls = document.querySelectorAll('[data-gog-counter]');
  if (!counterEls.length) return;

  const count = await supabaseCount();
  if (count !== null) {
    counterEls.forEach(el => {
      el.textContent = count.toLocaleString();
    });
  }
}

// ── Init ────────────────────────────────────────────────────────────────────

document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('gog-waitlist-form');
  if (form) {
    form.addEventListener('submit', handleWaitlistSubmit);
  }

  // Load counter on page load
  refreshCounter();
});
