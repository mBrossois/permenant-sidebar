<script setup>
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from '@tauri-apps/api/event';

listen('mouse-at-edge', (event) => {
  openSidebar()
});

const sidebarAnimation = ref('')

function openSidebar() {
  sidebarAnimation.value = 'animate-sidepanel-in'
} 

async function closeSidebar() {
   sidebarAnimation.value = 'animate-sidepanel-out'
   await invoke("close_sidepanel")
}

const currentTime = ref(new Date().toLocaleTimeString('nl-NL', { hour: '2-digit', minute: '2-digit' }))

function updateTime() {
  currentTime.value = new Date().toLocaleTimeString('nl-NL', { hour: '2-digit', minute: '2-digit' })
  window.requestAnimationFrame(updateTime)
}

window.requestAnimationFrame(updateTime)
</script>

<template>
  <main class="container" :class="sidebarAnimation">
    <div class="hover-bar"/>
    <div class="sidebar" @mouseleave="closeSidebar">
      <p class="time">{{ currentTime }}</p>
    </div>
  </main>
</template>

<style scoped>

</style>
<style>
:root {
  font-family: 'Lily Script One', Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}

.hover-bar {
  position: absolute;
  right: 0;
  top: 0;
  width: 2px;
  height: 48px;
  background-color: #67FFDE;
  transition: right ease-in-out 100ms;
}

.sidebar {
  position: absolute;
  right: -50px;
  top: 0;
  width: 48px;
  height: 316px;
  border-radius: 15px;
  background-color: #67FFDE;
  background: linear-gradient(120deg, #67FFDE, #FF851B);
  transition: right ease-in-out 200ms;
}

.container.animate-sidepanel-in .sidebar {
  right: 0;
}

.container.animate-sidepanel-out .sidebar {
  right: -50px;
}

.container.animate-sidepanel-in .hover-bar {
  right: -10px;
}

.container.animate-sidepanel-out .hover-bar {
  right: 0;
}

.time {
  font-size: 32px;
  color: #000000;
  transform: rotate(90deg);
  margin-top: 32px;
}
</style>