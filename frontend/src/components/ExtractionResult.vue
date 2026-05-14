import { defineComponent, ref } from 'vue'
import type { ExtractionResponse } from '../api/types'

export default defineComponent({
  name: 'ExtractionResult',
  props: {
    result: { type: Object as () => ExtractionResponse, required: true },
  },
  setup(props) {
    const activeTab = ref<'text' | 'metadata'>('text')

    function formatSize(bytes: number): string {
      if (bytes < 1024) return `${bytes} B`
      if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
      return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
    }

    function copyText() {
      navigator.clipboard.writeText(props.result.text)
    }

    return { activeTab, formatSize, copyText }
  },
  template: `
    <div class="result-card">
      <div class="result-header">
        <div class="result-title">
          <span class="format-badge">{{ result.format }}</span>
          <span v-if="result.metadata?.title" class="doc-title">{{ result.metadata.title }}</span>
          <span class="result-id">{{ result.request_id.slice(0, 8) }}</span>
        </div>
        <span class="size-tag">{{ formatSize(result.size_bytes) }}</span>
      </div>

      <div class="tabs">
        <button class="tab" :class="{ active: activeTab === 'text' }" @click="activeTab = 'text'">Extracted Text</button>
        <button class="tab" :class="{ active: activeTab === 'metadata' }" @click="activeTab = 'metadata'">Metadata</button>
      </div>

      <div v-if="activeTab === 'text'" class="tab-content">
        <button class="copy-btn" @click="copyText">Copy</button>
        <pre class="text-output">{{ result.text }}</pre>
      </div>

      <div v-else class="tab-content">
        <table v-if="result.metadata" class="meta-table">
          <tr><td class="meta-key">Title</td><td>{{ result.metadata.title ?? '—' }}</td></tr>
          <tr><td class="meta-key">Author</td><td>{{ result.metadata.author ?? '—' }}</td></tr>
          <tr><td class="meta-key">Pages</td><td>{{ result.metadata.page_count ?? '—' }}</td></tr>
          <tr><td class="meta-key">Format</td><td>{{ result.metadata.format }}</td></tr>
          <tr><td class="meta-key">File Size</td><td>{{ formatSize(result.metadata.file_size_bytes) }}</td></tr>
        </table>
        <p v-else class="empty">No metadata available</p>
      </div>
    </div>
  `,
})
