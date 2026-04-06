<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { auth } from '$lib/auth';

  onMount(() => {
    const unsub = auth.isAuthenticated.subscribe((v) => {
      if (v) goto('/boards');
      else goto('/login');
    });
    return unsub;
  });
</script>
