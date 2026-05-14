<script setup lang="ts">
import { ref } from 'vue'
import { extractDocument } from '../api'
import type { ExtractionResponse } from '../api/types'

const emit = defineEmits<{
  extracted: [result: ExtractionResponse]
  error: [message: string]
}>()

const dragging = ref(false)
const loading = ref(false)
const fileInput = ref<HTMLInputElement | null>(null)

function onDragOver(e: DragEvent) {
  e.preventDefault()
  dragging.value = true
}

function onDragLeave() {
  dragging.value = false
}

function onDrop(e: DragEvent) {
  e.preventDefault()
  dragging.value = false
  const file = e.dataTransfer?.files?.[0]
  if (file) upload(file)
}

function onFileChange(e: Event) {
  const target = e.target as HTMLInputElement
  const file = target.files?.[0]
  if (file) upload(file)
}

function openPicker() {
  fileInput.value?.click()
}

async function upload(file: File) {
  loading.value = true
  try {
    const result = await extractDocument(file)
    emit('extracted', result)
  } catch (err: unknown) {
    emit('error', err instanceof Error ? err.message : 'extraction failed')
  } finally {
    loading.value = false
    if (fileInput.value) fileInput.value.value = ''
  }
}
</script>

<template>
  <div
    class="uploader"
    :class="{ dragging, loading }"
    @dragover="onDragOver"
    @dragleave="onDragLeave"
    @drop="onDrop"
    @click="openPicker"
  >
    <input
      ref="fileInput"
      type="file"
      accept=".pdf,.docx,.html,.htm,.txt,.md"
      class="file-input"
      @change="onFileChange"
    />
    <div v-if="loading" class="spinner"></div>
    <div v-else class="upload-content">
      <svg class="upload-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
        <polyline points="17 8 12 3 7 8" />
        <line x1="12" y1="3" x2="12" y2="15" />
      </svg>
      <p class="upload-text">Drop a document here or <span class="link">browse</span></p>
      <p class="upload-hint">PDF, DOCX, HTML, TXT, Markdown</p>
    </div>
  </div>
</template>
