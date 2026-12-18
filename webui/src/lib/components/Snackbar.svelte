<script lang="ts">
  import { snackbar } from '../snackbar';
</script>

{#if $snackbar}
  <div class="snackbar snackbar-{$snackbar.type}" role="status">
    <span>{$snackbar.message}</span>
  </div>
{/if}
