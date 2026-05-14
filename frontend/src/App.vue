<script setup lang="ts">
import { ref, onMounted } from 'vue'
import type { ExtractionResponse } from './api/types'
import { checkHealth } from './api'
import FileUploader from './components/FileUploader.vue'
import ExtractionResult from './components/ExtractionResult.vue'
import StatusBadge from './components/StatusBadge.vue'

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
</script>

<template>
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
        <button class="back-btn" @click="reset">&larr; Extract another</button>
        <ExtractionResult :result="result" />
      </div>
    </main>
  </div>
</template>
