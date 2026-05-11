<script lang="ts">
    import { goto } from '$app/navigation';
    
    let username = $state('');
    let password = $state('');
    let error = $state('');

    async function login() {
        const res = await fetch('http://localhost:3001/api/auth/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ username, password })
        });
        const data = await res.json();
        
        if (data.token) {
            localStorage.setItem('token', data.token);
            goto('/samples');
        } else {
            error = data.error || 'Login failed';
        }
    }
</script>

<main style="max-width: 400px; margin: 2rem auto; font-family: sans-serif;">
    <h1>Login</h1>
    {#if error}
        <p style="color: red;">{error}</p>
    {/if}
    <form onsubmit={(e) => { e.preventDefault(); login(); }}>
        <div style="margin-bottom: 1rem;">
            <label for="username">Username</label><br/>
            <input id="username" type="text" bind:value={username} required style="width: 100%; padding: 0.5rem;" />
        </div>
        <div style="margin-bottom: 1rem;">
            <label for="password">Password</label><br/>
            <input id="password" type="password" bind:value={password} required style="width: 100%; padding: 0.5rem;" />
        </div>
        <button type="submit" style="padding: 0.5rem 1rem;">Login</button>
    </form>
</main>
