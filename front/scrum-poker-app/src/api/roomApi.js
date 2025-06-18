import instance from './axiosConfig';

const BASE_URL = process.env.REACT_APP_BACK_HOST_NAME;

export const submitEstimate = async (roomId, userName, estimate) => {
    try {
        const response = await instance.put(`/room/${roomId}`, {
            user_name: userName,
            estimate: Number(estimate) // Преобразуем в число
        }, {
            withCredentials: true
        });
        return response.data;
    } catch (error) {
        console.error('Error submitting estimate:', error);
        throw error;
    }
};

export const submitEstimateIsShown = async (roomId, isShown) => {
    try {
        await instance.patch(`/room/${roomId}/estimates/show`, {
            estimates: {},
            is_shown: isShown
        });
    } catch (err) {
        console.error('Error updating estimates visibility:', err);
    }
};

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

export const patchRoomParticipant = async (roomId, userName) => {
    const response = await instance.patch(`/room/${roomId}`, {
        userName
    }, {
        withCredentials: true
    });
    return response.data;
};
