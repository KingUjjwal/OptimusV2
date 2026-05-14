import { defineComponent, ref, onMounted } from 'vue'
import type { ExtractionResponse } from './api/types'
import { checkHealth } from './api'
import FileUploader from './components/FileUploader.vue'
import ExtractionResult from './components/ExtractionResult.vue'
import StatusBadge from './components/StatusBadge.vue'

export default defineComponent({
  name: 'App',
  components: { FileUploader, ExtractionResult, StatusBadge },
  setup() {
    const serverStatus = ref<'ok' | 'error' | 'unknown'>('unknown')
    const result = ref<ExtractionResponse | null>(null)
    const errorMsg = ref<string | null>(null)

    onMounted(async () => {
      try {
        await checkHealth()
        serverStatus.value = 'ok'
      } catch {
        serverStatus.value = 'error'
      }
    })

    function onExtracted(data: ExtractionResponse) {
      result.value = data
      errorMsg.value = null
    }

    function onError(msg: string) {
      errorMsg.value = msg
      result.value = null
    }

    function reset() {
      result.value = null
      errorMsg.value = null
    }

    return { serverStatus, result, errorMsg, onExtracted, onError, reset }
  },
  template: `
    <div class="app">
      <header class="app-header">
        <div class="logo-area">
          <h1>Optimus</h1>
          <span class="tagline">Document Extractor</span>
        </div>
        <StatusBadge :status="serverStatus" />
      </header>

      <main class="app-main">
        <div v-if="!result" class="upload-section">
          <FileUploader @extracted="onExtracted" @error="onError" />
          <div v-if="errorMsg" class="error-banner">
            <strong>Extraction failed:</strong> {{ errorMsg }}
          </div>
        </div>

        <div v-else class="result-section">
          <button class="back-btn" @click="reset">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18">
              <line x1="19" y1="12" x2="5" y2="12"/>
              <polyline points="12 19 5 12 12 5"/>
            </svg>
            Extract another
          </button>
          <ExtractionResult :result="result" />
        </div>
      </main>
    </div>
  `,
})
