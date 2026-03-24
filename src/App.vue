<script setup>
import { ref, useTemplateRef } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from '@tauri-apps/api/event';

listen('mouse-at-edge', (event) => {
  openSidebar()
});

const sidebarAnimation = ref('')

function openSidebar() {
  sidebarAnimation.value = 'animate-in'
} 

async function closeSidebar() {
   sidebarAnimation.value = 'animate-out'
   setTimeout(() => {invoke("close_sidepanel")}, 200)
}
</script>

<template>
  <main class="container" @mouseleave="closeSidebar">
    <div class="hover-bar" @mouseenter="openSidebar"/>
    <!-- <div class="sidebar" :class="sidebarAnimation"> -->
      
    <!-- </div> -->
  </main>
</template>

<style scoped>

</style>
<style>
:root {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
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
  /* position: absolute;
  top: 40px; */
  /* right: 48px; */
  width: 2px;
  height: 48px;
  background-color: #67FFDE;
}

.sidebar {
  position: absolute;
  right: 0;
  top: 0;
  width: 48px;
  height: 316px;
  border-radius: 15px;
  background-color: #67FFDE;
  background: linear-gradient(120deg, #67FFDE, #FF851B);
  transition: right ease-in-out 200ms;
}

.sidebar.animate-in {
  right: 48px;
}

.sidebar.animate-out {
  right: 0;
}
</style>