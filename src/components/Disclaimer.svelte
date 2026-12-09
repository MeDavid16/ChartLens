<script lang="ts">
  let { text }: { text: string } = $props();
</script>
<footer class="disclaimer muted">{text}</footer>
<style>.disclaimer { font-size: 11px; line-height: 1.5; border-top: 1px solid var(--rule); padding-top: 10px; margin-top: 16px; max-width: 110ch; }</style>
