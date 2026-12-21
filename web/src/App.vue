<script setup lang="ts">
import HelloWorld from './components/HelloWorld.vue'
import TheWelcome from './components/TheWelcome.vue'
import {ref, onMounted} from 'vue'

interface HealthResponse {
  status: string
}

const status = ref<string>('Mengecek Server...')
const error = ref<string | null>(null)

const apiUrl = import.meta.env.VITE_API_URL || 'http://localhost:3000'

async function checkHealth() {
  error.value = null
  try {
    const response = await fetch(`${apiUrl}/health`)
    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`)
    }

    const data: HealthResponse = await response.json()
    status.value = data.status
  } catch (err) {
    error.value =  err instanceof Error ? err.message : 'Terjadi Kesalahan'
    status.value = 'Tidak Dapat Menghubungi Server'
  }
}

onMounted(() => {
  checkHealth()
})
</script>

<template>
  <header>
    <img alt="Vue logo" class="logo" src="./assets/logo.svg" width="125" height="125" />

    <div class="wrapper">
      <HelloWorld msg="You did it!" />
    </div>
  </header>

  <main>
    <h1>Status Backend Axum</h1>
    <p>Status: <strong>{{ status }}</strong></p>
    <p v-if="error" style="color: red;">Error: {{ error }}</p>
    <button @click="checkHealth">Cek Ulang</button>
  </main>
</template>

<style scoped>
header {
  line-height: 1.5;
}

.logo {
  display: block;
  margin: 0 auto 2rem;
}

@media (min-width: 1024px) {
  header {
    display: flex;
    place-items: center;
    padding-right: calc(var(--section-gap) / 2);
  }

  .logo {
    margin: 0 2rem 0 0;
  }

  header .wrapper {
    display: flex;
    place-items: flex-start;
    flex-wrap: wrap;
  }
}
</style>
