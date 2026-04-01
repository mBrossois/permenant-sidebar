<script setup>
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from '@tauri-apps/api/event';
import stopwatchIcon from "./assets/img/stopwatch.svg";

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
      <div class="buttons">
        <button class="button"></button>
        <button class="button">
          <img :src="stopwatchIcon" alt="Stopwatch" height="24" width="24" />
        </button>
      </div>
    </div>
  </main>
</template>

<style scoped>

</style>
<style>
* {
  box-sizing: border-box;
}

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

  --orange-color-primary: #ff851b;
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
  right: -58px;
  top: 0;
  width: 56px;
  height: 316px;
  border-radius: 15px;
  background-color: #67FFDE;
  background: linear-gradient(120deg, #67FFDE, #FF851B);
  transition: right ease-in-out 200ms;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
}

.container.animate-sidepanel-in .sidebar {
  right: 0;
}

.container.animate-sidepanel-out .sidebar {
  right: -58px;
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

.buttons {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.button {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  background-color: transparent;
  border-radius: 5px;
  border: 1px inset #00000029;
  padding: 0;
  margin: 0;
  cursor: pointer;
  box-shadow: 2px 2px 2px 1px #0000001f;

  transition: background-color 0.2s ease, outline 0.2s ease;
  &:hover {
    background-color: #ff851b40;
    outline: 1px solid #000000b9;
  }
}
</style>