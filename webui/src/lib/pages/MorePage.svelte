<script lang="ts">
  import MaintenancePanel from './MaintenancePanel.svelte';
  import AboutPanel from './AboutPanel.svelte';
  import AppearancePanel from './AppearancePanel.svelte';
  import BackupPanel from './BackupPanel.svelte';
</script>

<div class="page page-stack">
  <AboutPanel />
  <AppearancePanel />
  <BackupPanel />
  <MaintenancePanel />
</div>
