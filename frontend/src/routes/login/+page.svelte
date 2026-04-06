<script lang="ts">
  import { goto } from '$app/navigation';
  import { api } from '$lib/api';
  import { auth } from '$lib/auth';

  let email = $state('');
  let password = $state('');
  let error = $state('');
  let loading = $state(false);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    error = '';
    loading = true;
    try {
      const res = await api.login({ email, password });
      auth.setAuth(res.token, res.user);
      goto('/boards');
    } catch (err: unknown) {
      error = err instanceof Error ? err.message : 'Login gagal';
    } finally {
      loading = false;
    }
  }
</script>

<div class="auth-page">
  <div class="auth-card">
    <h1>Masuk</h1>
    <form onsubmit={submit}>
      <label>
        Email
        <input type="email" bind:value={email} required autocomplete="email" />
      </label>
      <label>
        Password
        <input type="password" bind:value={password} required autocomplete="current-password" />
      </label>
      {#if error}
        <p class="error">{error}</p>
      {/if}
      <button type="submit" disabled={loading}>
        {loading ? 'Memuat...' : 'Masuk'}
      </button>
    </form>
    <p>Belum punya akun? <a href="/register">Daftar</a></p>
  </div>
</div>

<style>
  .auth-page {
    min-height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #f0f2f5;
  }
  .auth-card {
    background: white;
    padding: 2rem;
    border-radius: 8px;
    box-shadow: 0 2px 8px rgba(0,0,0,0.1);
    width: 100%;
    max-width: 380px;
  }
  h1 { margin: 0 0 1.5rem; font-size: 1.5rem; color: #1a1a1a; }
  label { display: flex; flex-direction: column; gap: 4px; margin-bottom: 1rem; font-size: 0.875rem; font-weight: 500; }
  input {
    padding: 0.5rem 0.75rem;
    border: 1px solid #ddd;
    border-radius: 4px;
    font-size: 1rem;
  }
  input:focus { outline: none; border-color: #0079BF; }
  button {
    width: 100%;
    padding: 0.625rem;
    background: #0079BF;
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 1rem;
    cursor: pointer;
    margin-top: 0.5rem;
  }
  button:disabled { opacity: 0.6; cursor: not-allowed; }
  .error { color: #e53e3e; font-size: 0.875rem; margin: 0.25rem 0; }
  p { margin-top: 1rem; font-size: 0.875rem; text-align: center; }
  a { color: #0079BF; }
</style>
