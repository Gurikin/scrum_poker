import axios from 'axios';

const instance = axios.create({
  baseURL: process.env.REACT_APP_BACK_HOST_NAME,
  withCredentials: true // Автоматически добавляет cookies ко всем запросам
});

export default instance;