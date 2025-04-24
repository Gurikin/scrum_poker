import React from 'react';

const ParticipantsList = ({ participants }) => {
  return (
    <div className="participants-list">
      <h3>Participants</h3>
      <ul>
        {participants.map((participant, index) => (
          <li key={index}>{participant.user_name}</li>
        ))}
      </ul>
    </div>
  );
};

export default ParticipantsList;