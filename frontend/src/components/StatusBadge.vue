import { defineComponent } from 'vue'

export default defineComponent({
  name: 'StatusBadge',
  props: {
    status: { type: String, default: 'unknown' },
  },
  computed: {
    color(): string {
      switch (this.status) {
        case 'ok': return '#22c55e'
        case 'error': return '#ef4444'
        default: return '#a3a3a3'
      }
    },
    label(): string {
      switch (this.status) {
        case 'ok': return 'Connected'
        case 'error': return 'Disconnected'
        default: return 'Checking...'
      }
    },
  },
  template: `
    <span class="status-badge" :style="{ '--dot-color': color }">
      <span class="dot"></span>
      {{ label }}
    </span>
  `,
})
