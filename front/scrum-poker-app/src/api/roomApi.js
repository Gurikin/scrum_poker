import instance from './axiosConfig';

const BASE_URL = process.env.REACT_APP_BACK_HOST_NAME;

export const createRoom = async (userName) => {
    const response = await instance.post(`${BASE_URL}/room`, {
        userName
    });
    return response.data;
};

export const getRoom = async (roomId) => {
    try {
        const response = await instance.get(`/room/${roomId}`);
        return response.data;
    } catch (error) {
        console.error('Error fetching room data:', error);
        throw error;
    }
};
