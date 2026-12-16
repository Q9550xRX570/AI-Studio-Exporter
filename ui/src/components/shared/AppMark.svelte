<script lang="ts">
  interface Props {
    size?: number;
    opacity?: number;
  }
  let { size = 18, opacity = 1 }: Props = $props();
</script>

<!-- Original AI Studio Exporter mark (no Google, Gemini, AI Studio, or Antigravity trademarks) -->
<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  aria-hidden="true"
  style:opacity={opacity}
>
  <rect
    x="3"
    y="3"
    width="18"
    height="18"
    rx="4.5"
    stroke="currentColor"
    stroke-width="1.6"
  />
  <path
    d="M8.25 14.75V16.25C8.25 16.8 8.7 17.25 9.25 17.25H14.75C15.3 17.25 15.75 16.8 15.75 16.25V14.75"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
  />
  <path
    d="M12 13.75V7.25M12 7.25L9.25 10M12 7.25L14.75 10"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
  />
</svg>
