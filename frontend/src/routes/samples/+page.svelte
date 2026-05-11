<script lang="ts">
    import { onMount } from 'svelte';

    type SampleGeoJson = {
        id: number;
        name: string;
        geom: any;
    };

    let samples = $state<SampleGeoJson[]>([]);
    let name = $state('');
    let lat = $state(0);
    let lng = $state(0);

    async function loadSamples() {
        const res = await fetch('http://localhost:3001/api/samples');
        samples = await res.json();
    }

    async function submitSample() {
        const res = await fetch('http://localhost:3001/api/samples', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ name, lat, lng })
        });
        if (res.ok) {
            name = '';
            lat = 0;
            lng = 0;
            await loadSamples();
        }
    }

    onMount(() => {
        loadSamples();
    });
</script>

<main style="max-width: 800px; margin: 2rem auto; font-family: sans-serif;">
    <h1>Samples</h1>
    <form onsubmit={(e) => { e.preventDefault(); submitSample(); }} style="margin-bottom: 2rem; padding: 1rem; border: 1px solid #ccc;">
        <h3>Add New Sample</h3>
        <div style="display: flex; gap: 1rem; align-items: center;">
            <input type="text" placeholder="Name" bind:value={name} required />
            <input type="number" step="any" placeholder="Latitude" bind:value={lat} required />
            <input type="number" step="any" placeholder="Longitude" bind:value={lng} required />
            <button type="submit">Submit</button>
        </div>
    </form>

    <table style="width: 100%; border-collapse: collapse;">
        <thead>
            <tr>
                <th style="border: 1px solid #ccc; padding: 0.5rem;">ID</th>
                <th style="border: 1px solid #ccc; padding: 0.5rem;">Name</th>
                <th style="border: 1px solid #ccc; padding: 0.5rem;">Geometry (GeoJSON)</th>
            </tr>
        </thead>
        <tbody>
            {#each samples as sample}
                <tr>
                    <td style="border: 1px solid #ccc; padding: 0.5rem;">{sample.id}</td>
                    <td style="border: 1px solid #ccc; padding: 0.5rem;">{sample.name}</td>
                    <td style="border: 1px solid #ccc; padding: 0.5rem;">
                        <pre style="margin: 0; font-size: 0.8rem;">{JSON.stringify(sample.geom, null, 2)}</pre>
                    </td>
                </tr>
            {/each}
        </tbody>
    </table>
</main>
