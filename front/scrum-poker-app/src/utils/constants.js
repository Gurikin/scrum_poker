export const GRADE_VALUES = [0, 0.5, 1, 2, 3, 4, 5, 8, 10, 15, 25, 50];

export const API_ENDPOINTS = {
  GREET: '/greet',
  ROOM: '/room',
  ROOM_BY_ID: (id) => `/room/${id}`
};

export const LOCAL_STORAGE_KEYS = {
  USER_NAME: 'scrumPokerUserName',
  ROOM_ID: 'scrumPokerRoomId'
};